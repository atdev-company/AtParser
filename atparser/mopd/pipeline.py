"""Connects the document readers with a local page OCR model."""
from collections import Counter, defaultdict
import os
from contextlib import ExitStack, nullcontext
from itertools import islice
import json
import hashlib
import html
from pathlib import Path
import re
import shutil
import tempfile
import time

from .. import figvlm
from . import codes, core, documents, drawn, evidence, flow, formulas, furniture, notation, office, page_retry, pose, printweb, regions, render, salvage, tiles, votes  # noqa: F401
from .model import MOPD
from .standard import normalize, scan_placeholder
from . import docpic
from . import finish
from . import lettering
from . import panes
from . import letters
from . import listlevels
from . import marks
from . import pictitle
from . import respell
from . import values
from . import cards
from . import saying

_MARKER = re.compile(r"^<!--\s*page\s+\d+\s*-->[ \t]*(?:\n|$)", re.M)
_UNSAFE = marks.Active


def _sources(page_mds, marked, md, fmt):
    if fmt in ("md", "txt"):
        return [md]
    if page_mds:
        return [s for _, s in page_mds]
    segments = _MARKER.split(marked)
    return [s.strip("\n") for s in segments[1:]] if len(segments) > 1 else [md]


def merge(fmt, native, ocr, *, physical=None, pdf=None, drawn=False, known=None, logical=False, path=None):
    ocr = [normalize(s) for s in ocr]
    if fmt in render.RASTERS:
        return [s or (native[0] if n == 0 else "") for n, s in enumerate(ocr)] or native
    module = documents if fmt in render.DOCS else office if fmt in render.OFFICE else flow
    printed = [normalize(text) for page in (physical or {}).values() for _, text in page if text]
    scope = core.document_scope(native, printed or ocr, pdf, drawn, known)
    shown = core._EVIDENCE.set(not logical)
    words = core._KNOWN_WORDS.set(core.Known([*core.picture_lines(known), *(v for page in native for v in core.body_lines(page))])
                                  if core._NEW_CELLS == "1" else None)
    forms = core._LEARNED.set(core.learn_forms(native, ocr) if fmt in render.DOCS and fmt != "pdf" else None)
    heads = core._HEADINGS.set(frozenset(core.norm(b) for page in native for b in core.blocks(page) if core.kind(b) == "heading"))
    refused, lettering = evidence.judge(pdf, ocr, native, strict=fmt != "pdf", furniture=furniture.in_file(path, fmt)) if pdf and _PROOF == "1" else (frozenset(), frozenset())
    positioned = core._NO_TABLES_IN_FILE.set(fmt == "pdf")
    gone, drawn_words = core._REFUSED.set(refused), core._LETTERING.set(lettering)
    try:
        if physical and fmt in {"epub", "html", "md"}:
            return flow.merge(fmt, native, ocr, physical=physical)
        merged = module.merge(fmt, native, ocr)
        return core.drop_reflowed(native, core.drop_furniture(native, merged) if fmt != "pdf" else merged)
    finally:
        core._REFUSED.reset(gone)
        core._LETTERING.reset(drawn_words)
        core._NO_TABLES_IN_FILE.reset(positioned)
        core._HEADINGS.reset(heads)
        core._LEARNED.reset(forms)
        core._KNOWN_WORDS.reset(words)
        core._EVIDENCE.reset(shown)
        core._DOCUMENT.reset(scope)


def _accepted(result):
    raw = result["raw"].strip()
    return (result["finish"] in _ENDED and bool(raw)
            and not result.get("violations") and not _UNSAFE.search(raw))


_ENDED = ("stop", "stop_rescued")


def _predict(reader, items, info, *, native=None, ended=_ENDED):
    reader = notation.Reader(reader)
    while batch := list(islice(items, reader.batch_size)):
        results = reader.read([im for _, im in batch])
        if len(results) != len(batch):
            raise RuntimeError("MOPD result count does not match the input batch")
        if native is not None:
            results = page_retry.recover(reader, batch, results, native, _accepted, _UNSAFE)
        for (item, _), result in zip(batch, results):
            raw = result["raw"].strip()
            ok = _accepted(result)
            whole = native is not None or result["finish"] in ended
            if not ok and whole and not _UNSAFE.search(raw):
                text = (salvage.salvage(result, page_retry._source(item, native), _UNSAFE) if native is not None
                        else salvage.salvage(dict(result, initial=None), "", _UNSAFE))
                if text and not _UNSAFE.search(text):
                    result = dict(result, raw=text, salvaged=True, cut=marks.cut_off(raw), guessed=marks.type_guessed(raw, text))
                    raw, ok = text, True
                    info["warnings"].append(f"Recovered part of a rejected MOPD output at {item}.")
            info["readings"].append(dict(result, **item, accepted=ok))
            if not ok:
                info["warnings"].append(f"Rejected MOPD output at {item}. Kept native content.")
            yield item, raw if ok else ""


def _without_duplicate_attachments(pages, resolver):
    if not resolver.duplicates:
        return pages
    result = []
    for n, page in enumerate(pages, 1):
        for (a, b), attrs, text, _ in reversed(figvlm._plan(page, False)):
            src = figvlm._A_SRC.search(attrs)
            if src and html.unescape(src[1]) in resolver.duplicates and not text.strip():
                page = page[:a] + page[b:]
        result.append(page)
    return result


_MINOR = ' data-minor="1"'


def _worded(value):
    words = core._FIG.sub(lambda m: m[2] if core._CHILD.search(m[2]) else "", re.sub(r"<picture_description>.*?</picture_description>", "", value, flags=re.S | re.I))
    return value.replace(_MINOR, "") if _MINOR in value and core.norm(core._TAG.sub("", words)) else value


def _without_ornaments(pages):
    marked = [core._FIG.sub(lambda m: "\0" if _MINOR in _worded(m[0]) else _worded(m[0]), page) if _MINOR in page else page for page in pages]
    return [re.sub(r"\n+(?:\0\n+)+", "\n\n", page).replace("\0", "").strip("\n") if "\0" in page else page for page in marked]


def _with_small_pictures(plain, marked):
    cell = re.compile(r"(<t[dh]\b[^>]*>)(.*?)(?=</t[dh]>)", re.S)
    letters = lambda text: "".join(core._TAG.sub("", core._FIG.sub("", text)).split())
    form = lambda b: (core.kind(b), letters(b), len(cell.findall(b)))
    result = []
    for page, other in zip(plain, marked):
        parts, others = core.blocks(page), core.blocks(other)
        if _MINOR not in other or list(map(form, parts)) == [form(b) for b in others if _MINOR not in b or core.kind(b) != "figure"]:
            result.append(other if _MINOR in other else page)
            continue
        ends = [sum(len(letters(b)) for b in parts[:i + 1]) for i in range(len(parts))]
        put, at, tables = defaultdict(list), 0, set()
        for b in others:
            if _MINOR in b:
                same = next((i for i, p in enumerate(parts) if i not in tables and core.kind(b) == "table" and form(p) == form(b)), None)
                if same is not None:
                    tables.add(same)
                    full = iter(cell.findall(b))
                    parts[same] = cell.sub(lambda m: m[1] + (v if _MINOR in (v := next(full)[1]) else m[2]), parts[same])
                else:
                    for m in core._FIG.finditer(b):
                        if _MINOR in m[0]:
                            before = at + len(letters(b[:m.start()]))
                            i = next((i for i, end in enumerate(ends) if end > before), len(parts))
                            put[i + (i < len(parts) and before > (ends[i - 1] if i else 0))].append(m[0])
            at += len(letters(b))
        result.append("\n\n".join(v for i in range(len(parts) + 1) for v in (*put[i], *parts[i:i + 1])))
    return result


def _open_slot(attrs, inner):
    return (not core._TYPE.search(attrs) and bool(figvlm._A_KIND.search(attrs))
            and not core._CHILD.search(inner) and "<" not in inner)


def _poster(parts):
    first = next((m for b in parts if core.kind(b) == "figure" for m in core._FIG.finditer(b)), None)
    inner = values.inside(parts)
    return f"<figure{first[1]}>\n{inner}\n</figure>" if first else inner


def _link_by_label(pages):
    slots, reads = defaultdict(list), []
    for n, page in enumerate(pages):
        for span, attrs, inner, _ in figvlm._plan(page, False):
            key = core.norm(inner)
            if _open_slot(attrs, inner) and len(key) >= 8:
                slots[key].append((n, span))
            elif not figvlm._A_KIND.search(attrs) and core._CHILD.search(inner):
                reads.append((n, span, key))
    edits = []
    for label, places in slots.items():
        found = [r for r in reads if label in r[2]]
        if len(places) == len(found) == 1:
            (n, (a, b)), (m, (c, d), _) = places[0], found[0]
            if sum(other in found[0][2] for other in slots) == 1:
                edits += [(n, a, b, core.merge_figure(pages[n][a:b], pages[m][c:d])), (m, c, d, "")]
    pages = list(pages)
    for n, a, b, value in sorted(edits, reverse=True):
        pages[n] = pages[n][:a] + value + pages[n][b:]
    return pages


_DEDUP_TABLES = os.environ.get("ATPARSER_DEDUP_TABLES", "1")
_ECHO = os.environ.get("ATPARSER_ECHO", "1")
_UNLOCATED = os.environ.get("ATPARSER_UNLOCATED", "1")
_PDFSHEET = os.environ.get("ATPARSER_PDFSHEET", "1")
_LOGICAL_TEXT = os.environ.get("ATPARSER_LOGICAL_TEXT", "0")
_KNOWN = os.environ.get("ATPARSER_KNOWN", "1")
_KEEP_BARE = os.environ.get("ATPARSER_KEEP_BARE", "1")
_ONE_PICTURE = os.environ.get("ATPARSER_ONE_PICTURE", "1")
_PROOF = os.environ.get("ATPARSER_PROOF", "1")


def _read_into(tag, normalized, merged, verdict=None):
    parts = core.blocks(normalized)
    if verdict and verdict[0] == "figure":
        return core.merge_figure(tag, docpic.figure(core.unfenced(normalized), verdict[1], _poster))
    layout = verdict or len(parts) > 1 and any(
        core.kind(b) in {"figure", "heading", "code", "table", "formula"} for b in parts)
    if layout and not verdict and not core.document_like(parts):
        return core.merge_figure(tag, _poster(core.blocks(core.unfenced(normalized))))
    if layout:
        parts = core.picture_markdown(verdict[1] if verdict else parts)
        first = next((i for i, b in enumerate(parts) if core.kind(b) == "figure"), None)
        if first is not None:
            parts[first] = core.merge_figure(tag, parts[first])
        else:
            parts.insert(0, core.merge_figure(tag, "") if merged else tag)
        return "\n\n".join(parts)
    return core.merge_figure(tag, normalized)


def _without_held_tables(value, page):
    parts = core.blocks(value)
    if len(parts) < 2:
        return value
    others = [b for b in core.blocks(page) if core.kind(b) == "table"]
    kept = [b for b in parts if not (core.kind(b) == "table" and not core._FIG.fullmatch(b.strip())
                                      and core._parser_has(b, others))]
    return value if len(kept) == len(parts) else "\n\n".join(kept)


def _bare(tag):
    m = core._FIG.search(tag)
    attrs = core._TYPE.sub("", m[1])
    alt = re.search(r'\sdata-alt="([^"]*)"', attrs)
    attrs = re.sub(r'\sdata-alt="[^"]*"', "", attrs)
    label = html.unescape(alt[1]) if alt else m[2].split("<", 1)[0].strip()
    return f"<figure{attrs.rstrip()}>{label}</figure>"


_LABELS = re.compile(r"<picture_description>.*?</picture_description>|</?(?:picture_text|figcaption)>", re.I | re.S)


def _seen_type(reading, image, *others):
    figure = core._FIG.fullmatch(reading.strip())
    if not figure:
        return reading
    shown = docpic.read_as(_LABELS.sub("\n", figure[2]).strip(), image)
    known = shown[1] if shown and shown[0] == "figure" else None
    known = known or next((m[1] for other in others if other and (m := core._TYPE.search(other)) and m[1] != "other"), None)
    return core._TYPE.sub(f'data-type="{known}"', reading, count=1) if known else reading


def _keep_type(value, tag):
    kept = core._TYPE.search(tag)
    first = core._FIG.search(value)
    if kept and first and not core._TYPE.search(first[1]):
        return value[:first.start()] + f'<figure data-type="{kept[1]}"' + value[first.start() + len("<figure"):]
    return value


_ECHO_TAG = os.environ.get("ATPARSER_ECHO_TAG", "1")
_DOC_PICTURE = os.environ.get("ATPARSER_DOC_PICTURE", "1")


def _lines_of(text):
    return [line for line in text.splitlines() if line.strip()]


def _body_echo(tag, page):
    m = core._FIG.search(tag)
    if not m or core._SRC_REF.search(m[1]) is None and "data-bbox" not in m[1]:
        return tag
    body = [k for b in core.blocks(page) if not core._FIG.search(b) for k in map(core.norm, b.splitlines()) if k]
    if not body:
        return tag
    flat = "\n".join(body)

    def echo(child):
        if child[1].lower() != "picture_text":
            return child[0]
        own = [k for line in _lines_of(core._TAG.sub("\n", child[0])) if len(k := core.norm(line)) >= 4]
        held = sum(1 for k in own if k in flat or any(abs(len(h) - len(k)) <= 2 + len(k) // 4 and core._ratio(k, h) >= .85 for h in body))
        return "" if len(own) >= 2 and held >= .6 * len(own) else child[0]
    inner = core._CHILD.sub(echo, m[2])
    return tag if inner == m[2] else tag[:m.start(2)] + inner + tag[m.end(2):]


def _page_covers(value, page_tag):
    captions = [core._TAG.sub("", c[0]) for m in core._FIG.finditer(page_tag) for c in core._CHILD.finditer(m[2]) if c[1].lower() == "figcaption"]
    page = [k for line in [*core.picture_lines([page_tag]), *captions] if len(k := core.norm(line)) >= 2]
    figure = [k for m in core._FIG.finditer(value) for k in map(core.norm, core.picture_lines([m[0]])) if len(k) >= 2]
    every = [k for line in core.picture_lines([value]) if len(k := core.norm(line)) >= 2]
    if not every or len(page) <= len(figure):
        return False

    def present(k):
        return any(k == h or abs(len(h) - len(k)) <= 2 + len(k) // 4 and core._ratio(k, h) >= .8 for h in page)
    return sum(map(present, every)) >= .8 * len(every)


_GUARD = os.environ.get("ATPARSER_GUARD", "1")
_COPIES = os.environ.get("ATPARSER_COPIES", "1")
_FORM = os.environ.get("ATPARSER_KEEP_FORM", "1")


def _units(page):
    tables, texts = [], []
    for b in core.blocks(page):
        if core._FIG.search(b):
            continue
        if core.kind(b) == "table":
            tables.append(frozenset(k for c in core._CELL.findall(b) if (k := core.norm(c))))
        else:
            texts += [k for line in core._TAG.sub("\n", b).splitlines() if len(k := core.norm(line)) >= 4]
    return tables, texts


def _never_less(page, image_page, native=None):
    tables, texts = _units(image_page)
    have_tables, _ = _units(page)
    for t in tables:
        if t and not any(len(t & h) >= .9 * len(t) and len(t & h) >= .9 * len(h) for h in have_tables):
            return image_page
    flat = core.norm(page)
    lines = [k for line in core._TAG.sub("\n", page).splitlines() if len(k := core.norm(line)) >= 2]
    if _COPIES != "1":
        texts = set(texts)
    count = Counter(lines)
    for unit, copies in Counter(texts).items():
        if count[unit] >= copies or flat.count(unit) >= copies:
            continue
        if sum(n for h, n in count.items() if h == unit or abs(len(h) - len(unit)) <= 2 + len(unit) // 4
               and core._ratio(unit, h) >= .8) < copies:
            return image_page
    if native is not None and drawn._KEEP_NATIVE == "1":
        body = Counter(k for line in core.body_lines(page) if (k := core.norm(core._TAG.sub("", line))))
        for unit, copies in Counter(k for line in core.body_lines(native) if (k := core.norm(core._TAG.sub("", line)))).items():
            if body[unit] < copies and sum(n for h, n in body.items() if h == unit or min(len(h), len(unit)) >= 4
                    and abs(len(h) - len(unit)) <= 2 + len(unit) // 4 and core._ratio(unit, h) >= .8) < copies:
                return image_page
    if _FORM == "1" and native is not None:
        own, now = _forms(native), _forms(page)
        if any(own[f] - now[f] for f in own):
            return image_page
    return page


def _forms(page):
    result = {"heading": Counter(), "list": Counter()}
    for b in core.blocks(page):
        if core.kind(b) in result and not core._FIG.search(b):
            result[core.kind(b)].update(k for line in b.splitlines() if (k := core.norm(line)))
    return result


_KNOWN_PICTURES = os.environ.get("ATPARSER_KNOWN_PICTURES", "1")


def _no_new_pictures(pages, transcribed=(), room=0):
    sourced = lambda m: figvlm._A_KIND.search(m[1]) or core._SRC_REF.search(m[1]) or "data-bbox" in m[1]
    words = lambda m: "".join(core._TAG.sub("", m[0]).split())
    result = []
    for n, page in enumerate(pages):
        own = Counter(words(m) for m in core._FIG.finditer(transcribed[n]) if not sourced(m)) if n < len(transcribed or ()) else Counter()

        def keep(m):
            nonlocal room
            if sourced(m):
                return m[0]
            own[words(m)] -= 1
            if own[words(m)] < 0:
                room -= 1
            return m[0] if own[words(m)] >= 0 or room >= 0 else ""
        result.append(core._FIG.sub(keep, page))
    return result


def _unlocated(pages, pdf, native, transcribed=()):
    sheets = regions.scan(pdf) if pdf and not any('data-ocr="needed"' in page for page in native) else None
    if not sheets:
        return pages
    slots = sum(1 for page in native for _, attrs, _, _ in figvlm._plan(page, False) if figvlm._A_KIND.search(attrs))
    return _no_new_pictures(pages, transcribed, max(0, regions.raster_count(sheets) - slots))


def _only_new_words(pages, native, reread):
    body = [line for page in native for line in core.body_lines(page)]
    if not body:
        return pages

    def keep(m):
        if figvlm._A_KIND.search(m[1]) or core._SRC_REF.search(m[1]) or "data-bbox" in m[1] or not re.search(r"<(?:picture_text|table)\b", m[2], re.I):
            return m[0]
        figure, printed = core.new_words(m[0], body)
        return figure if printed or core.is_diagram(m[0]) and not reread else ""
    return [core._FIG.sub(keep, page) for page in pages]


_LEVELS = os.environ.get("ATPARSER_PAGE_LEVELS", "1")


def _same_levels(pages, native, transcribed):
    if _LEVELS != "1" or not transcribed or not len(pages) == len(native) == len(transcribed):
        return pages
    level = lambda b: len(b) - len(b.lstrip("#"))
    result = []
    for page, source, picture in zip(pages, native, transcribed):
        heads = lambda text: {core.norm(b): level(b) for b in core.blocks(text) if core.kind(b) == "heading"}
        want = {k: v for k, v in heads(picture).items() if k and k not in heads(source)}
        if any(want.get(k, v) != v for k, v in heads(page).items()):
            page = "\n\n".join("#" * want.get(core.norm(b), level(b)) + b.lstrip("#") if core.kind(b) == "heading" else b
                               for b in core.blocks(page))
        result.append(page)
    return result


def _fit_levels(pages, native):
    levels = [[len(b) - len(b.lstrip("#")) for b in core.blocks(page) if core.kind(b) == "heading"] for page in native]
    unread = [not any(core.norm(line) for line in core.body_lines(page)) for page in native]
    if _LEVELS != "1" or len(pages) != len(native) or all(unread) or not any(unread):
        return pages
    result = list(pages)
    for i, page in enumerate(pages):
        parts = core.blocks(page) if unread[i] else []
        own = [len(b) - len(b.lstrip("#")) for b in parts if core.kind(b) == "heading"]
        if not own:
            continue
        before, after = [v for page_ in levels[:i] for v in page_], [v for page_ in levels[i + 1:] for v in page_]
        shift = 0
        if before.count(1) == 1 and 1 not in after and max(before + after) >= 2:
            shift = max(0, 2 - min(own))
        elif not any(core.norm(p) for p in pages[:i]) and own[0] == min(own) and own.count(own[0]) == 1:
            shift = 1 - own[0]
        if shift:
            result[i] = "\n\n".join("#" * min(6, len(b) - len(b.lstrip("#")) + shift) + b.lstrip("#") if core.kind(b) == "heading" else b
                                    for b in parts)
    return result


def _drop_echoes(pages, known):
    held = {k for line in core.picture_lines(known) if len(k := core.norm(line)) >= 2}
    if not held:
        return pages

    def present(k):
        return k in held or any(abs(len(h) - len(k)) <= 2 + len(k) // 4 and core._ratio(k, h) >= .8 for h in held)

    def echo(m):
        if figvlm._A_KIND.search(m[1]) or core._SRC_REF.search(m[1]) or "data-bbox" in m[1]:
            return m[0]
        lines = [k for c in core._CHILD.finditer(m[2]) if c[1].lower() in ("picture_text", "table")
                 for k in (core.norm(v) for v in (core._CELL.findall(c[0]) if c[1].lower() == "table"
                                                  else core._TAG.sub("", c[0]).splitlines())) if len(k) >= 2]
        return "" if lines and sum(map(present, lines)) >= .5 * len(lines) else m[0]
    return [core._FIG.sub(echo, page) for page in pages]


def _look_again(reader, keys, source, info):
    first = {key: k for k, key in reversed(keys.items())}
    items = (({"page": n, "figure": i, "look": 2}, render.rgb(source(n, i))) for n, i in first.values())
    before = len(info["readings"])
    texts = {keys[i["page"], i["figure"]]: text for i, text in _predict(reader, items, info, ended=_ENDED[:1])}
    cut = {keys[r["page"], r["figure"]] for r in info["readings"][before:] if r.get("cut")}
    return {k: (texts[key], key not in cut) for k, key in keys.items() if texts.get(key)}


_LOOKS = os.environ.get("ATPARSER_PIC_LOOKS", "2")


_FILE_LOOKS = os.environ.get("ATPARSER_FILE_LOOKS", "more")


def _file_looks(readings, path, fmt, native, resolver, reader, info):
    result = list(readings)
    figures = {n: v for n, text in enumerate(readings, 1) if text and lettering.whole(v := normalize(text))}
    if _FILE_LOOKS == "0" or _LOOKS != "2" or not figures:
        return result
    body = lettering.Body(native)
    for n, im in enumerate(render.pages(path, fmt, native, resolver, {"warnings": []}), 1):
        if n not in figures or im is None or not render.room_for_letters(im):
            continue
        first, value = result[n - 1], figures[n]
        stub = _stub(first, lambda: im.convert("RGB"))
        if not stub and not (_FILE_LOOKS == "more" and lettering.unsure(value)):
            continue
        before = len(info["readings"])
        items = [({"page": n, "rendered_page": n, "look": 2}, render.on_page(im.convert("RGB")))]
        second = next(text for _, text in _predict(reader, iter(items), info, ended=_ENDED[:1]))
        whole = not any(r.get("cut") for r in info["readings"][before:])
        if stub and whole and _stands_in(second, first, True) and lettering.whole(normalize(second)):
            first, second = second, first
            value = normalize(first)
        if stub and first and _same_end(first, second) and _stub(first, lambda: im.convert("RGB")):
            full = _below(render.Close(reader), {0: ({"page": n, "rendered_page": n}, first, lambda: im.convert("RGB"))}, info)
            if full and lettering.whole(normalize(full[0])):
                first, value = full[0], normalize(full[0])
        if second and lettering.unsure(value):
            other = normalize(second)
            picked = codes.pick(value, other, body)
            if picked == value and codes.doubted(value, other) and codes.titled(im.convert("RGB")):
                items = [({"page": n, "rendered_page": n, "look": 3}, codes.view(im.convert("RGB")))]
                third = next(text for _, text in _predict(reader, iter(items), info, ended=_ENDED[:1]))
                picked = codes.pick(value, codes.print_only(normalize(third)), body) if third else value
            first = picked if picked != value else lettering.more(value, other, body)
        result[n - 1] = first
    return result


def _size(text):
    return len(core.norm(core._TAG.sub("", re.sub(r"<picture_description>.*?</picture_description>", "", text, flags=re.S | re.I))))


_STUBS = os.environ.get("ATPARSER_PIC_STUBS", "1")
MANY, PART, MORE = 40, .4, 2


def _stub(text, picture):
    size = _size(text) if _STUBS == "1" else 0
    return size > 0 and (shown := letters.count(picture())) >= MANY and size < PART * shown


_REST = os.environ.get("ATPARSER_PIC_REST", "1")


def _joined(first, rest):
    first, rest = normalize(first), re.sub(r"\s*<picture_description>.*?</picture_description>", "", normalize(rest), flags=re.S | re.I)
    figure, parts = lettering.whole(first), core.blocks(rest)
    title = [v for block in core.blocks(first) if core.kind(block) != "table"
             for v in (core.picture_lines([block]) if core._FIG.search(block) else [re.sub(r"^#{1,6}\s+", "", w) for w in block.splitlines()])]
    title = [v for v in dict.fromkeys(map(str.strip, title)) if core.norm(v)]
    if not figure:
        return "\n\n".join(title + [rest])
    lines, tables = [], []
    for block in parts:
        for table in re.findall(r"<table\b.*?</table>", block, re.S | re.I):
            cells = [core._TAG.sub("", c).strip() for c in core._CELL.findall(table)]
            if 2 * sum(bool(_AMOUNT.fullmatch(c)) for c in cells) >= len(cells):
                tables.append(table)
                block = block.replace(table, "\n")
        block = re.sub(r"</t[dh]>|<br\s*/?>|</(?:picture_text|figcaption)>", "\n", block, flags=re.I)
        lines += [re.sub(r"^(?:#{1,6}|[-*+])\s+", "", w) for v in core._TAG.sub("", block).splitlines() if (w := v.strip())]
    held = {core.norm(v) for v in lines}
    text = "\n".join([v for v in title if core.norm(v) not in held] + lines)
    typ = core._TYPE.search(rest) if len(parts) == 1 else None
    typ = typ or core._TYPE.search(first)
    return "\n".join([f'<figure data-type="{typ[1] if typ else "other"}">', f"<picture_text>{text}</picture_text>", *tables, "</figure>"])


_AMOUNT = re.compile(r"[-+±(]?[\d.,\s]+[%)]?")


def _below(reader, asked, info):
    before, looks = len(info["readings"]), {}

    def items():
        for k, (item, text, picture) in asked.items():
            if (rest := letters.below_first_line(picture())) is not None:
                looks[len(looks)] = k
                yield {**item, "look": 3}, rest
    texts = [text for _, text in _predict(reader, items(), info, ended=_ENDED[:1])] if _REST == "1" and asked else []
    cut = [bool(r.get("cut")) or not r["accepted"] for r in info["readings"][before:]]
    return {looks[n]: _joined(asked[looks[n]][1], text) for n, text in enumerate(texts)
            if text and not cut[n] and _stands_in(text, asked[looks[n]][1], True)}


def _same_end(first, second):
    a, b = sorted((_size(first), _size(second or "")))
    return not a or b <= 1.25 * a


def _stands_in(second, first, stub):
    return bool(second) and _size(second) >= (MORE if stub else .9) * _size(first)


def _in_cell(value):
    out = ""
    for b in core.blocks(value):
        typ = core.kind(b)
        if typ not in ("figure", "table", "formula"):
            if typ == "code":
                b = html.escape(re.sub(r"(?m)^\s*(?:`{3,}|~{3,}).*$", "", b), quote=False)
            b = "<br>".join(filter(str.strip, re.sub(r"(?m)^\s*#{1,6}\s+", "", b).splitlines()))
            out += "<br>" if out and not out.endswith("\n") else ""
        out += b + ("\n" if typ in ("figure", "table", "formula") else "")
    return out.rstrip("\n")


def _scanned(readings, native, resolver, first=1):
    result = list(readings)
    for i, (reading, source) in enumerate(zip(readings, native)):
        if reading and scan_placeholder(source):
            attrs = figvlm._plan(source.strip(), False)[0][1]
            try:
                result[i] = docpic.page(normalize(reading), lambda: render.rgb(resolver(attrs, first + i)))
            except (OSError, ValueError, SyntaxError, render.Image.DecompressionBombError):
                pass
    return result


def _pane_readings(reader, readings, hashes, source, info):
    asked = {}
    for item, text, *_ in readings:
        key = hashes[item["page"], item["figure"]]
        if text and key not in asked and panes.asks(first := normalize(text)):
            asked[key] = item, first
    looked = []

    def items():
        for key, (item, _) in asked.items():
            if (shown := panes.view(render.rgb(source(item["page"], item["figure"])))) is not None:
                looked.append(key)
                yield {**item, "look": "pane"}, shown
    seen = [text for _, text in _predict(reader, items(), info, ended=_ENDED[:1])]
    joined = {key: (asked[key][1], panes.join(asked[key][1], normalize(text))) for key, text in zip(looked, seen) if text}
    return {key: new for key, (first, new) in joined.items() if new != first}


def _pictures(native, resolver, reader, info, *, only_open=False, every=False, skip=(), memo=None, again=None, third=None):
    merged = only_open or every
    if not merged:
        info["renderer"] = "embedded"
    spans, hashes, held, attributes = {}, {}, [], {}
    memo, first = {} if memo is None else memo, set()

    def inputs():
        for n, md in enumerate(native, 1):
            if n in skip:
                continue
            for i, ((a, b), attrs, inner, _) in enumerate(figvlm._plan(md, getattr(resolver, "fmt", None) == "pdf"), 1):
                if only_open and not _open_slot(attrs, inner):
                    continue
                if every and not figvlm._A_KIND.search(attrs):
                    continue
                raw = resolver(attrs, n)
                if raw == b"":
                    continue
                image = render.picture(raw)
                if image is None:
                    info["warnings"].append(f"Unresolved picture {i} on page {n}. Kept native content.")
                    continue
                if not render.room_for_letters(image):
                    continue
                spans[n, i], attributes[n, i], key = (a, b), attrs, hashlib.sha1(raw).hexdigest()
                hashes[n, i] = key
                if key in memo or key in first:
                    held.append({"page": n, "figure": i})
                    continue
                first.add(key)
                yield {"page": n, "figure": i}, image

    edits = defaultdict(list)
    body = lettering.Body(native)
    before = len(info["readings"])
    done = list(_predict(reader, inputs(), info))
    source = lambda n, i: resolver(attributes[n, i], n)
    faulty = {(r["page"], r["figure"]) for r in info["readings"][before:] if not r["accepted"] or r.get("cut")} if again is not None else set()
    guesses = {(r["page"], r["figure"]) for r in info["readings"][before:] if r.get("guessed")}
    stubs = {(i["page"], i["figure"]) for i, text in done if _stub(text, lambda: render.rgb(source(i["page"], i["figure"])))} - faulty if again is not None else set()
    looks = _look_again(again, {k: hashes[k] for k in hashes if k in faulty | stubs}, source, info) if faulty | stubs else {}
    for j, (i, text) in enumerate(done):
        k = i["page"], i["figure"]
        second, whole = looks.get(k, ("", False)) if k in faulty | stubs else (None, False)
        if (whole or not text) and _stands_in(second, text, k in stubs):
            text, second = second, text
            guesses.discard(k)
        done[j] = i, text, second, k in guesses
    asked = {j: (i, text, lambda i=i: render.rgb(source(i["page"], i["figure"]))) for j, (i, text, other, _) in enumerate(done)
             if (i["page"], i["figure"]) in stubs and text and _same_end(text, other) and _stub(text, lambda i=i: render.rgb(source(i["page"], i["figure"])))}
    for j, text in _below(reader, asked, info).items():
        done[j] = done[j][0], text, done[j][2], done[j][3]
    memo.update({hashes[i["page"], i["figure"]]: reading for i, *reading in done})
    readings = done + [(i, *memo[hashes[i["page"], i["figure"]]]) for i in held]
    paned = _pane_readings(reader, readings, hashes, source, info) if every and panes._ON == "1" else {}
    readings = [(i, paned.get(hashes[i["page"], i["figure"]], text), second, guessed) for i, text, second, guessed in readings]
    for item, text, second, guessed in readings:
        if text:
            n = item["page"]
            a, b = spans[n, item["figure"]]
            tag = native[n-1][a:b]
            normalized = normalize(text)
            pixels = lambda: render.rgb(resolver(figvlm._plan(tag, False)[0][1], n))
            if guessed:
                normalized = _seen_type(normalized, pixels, tag, second)
            verdict = docpic.read_as(normalized, pixels)
            if getattr(resolver, "fmt", None) == "pdf" and scan_placeholder(tag):
                value = documents.merge("pdf", [tag], _scanned([normalized], [tag], resolver, n))[0]
            elif every and not _open_slot(*figvlm._plan(tag, False)[0][1:3]):
                if _ECHO_TAG == "1":
                    tag = _body_echo(tag, native[n-1])
                if verdict == ("figure", None) and not core._FIG.search(normalized) and core._TYPE.search(tag):
                    verdict = "figure", core._TYPE.search(tag)[1]
                value = _keep_type(_read_into(_bare(tag), normalized, merged, verdict), tag)
                tag = lettering.without_captions(tag, body)
                printed = re.search(r"<(?:picture_text|table)\b", core._FIG.search(tag)[2], re.I)
                if printed and drawn._KEEP_NATIVE == "1":
                    printed = core.new_words(tag, body)[1]
                parts = core.blocks(normalized)
                doclike = any(core.kind(b) in ("table", "checkbox") and not core._FIG.search(b) for b in parts)
                doclike = verdict[0] == "body" if verdict else doclike or _DOC_PICTURE == "1" and core.written_document(parts)
                unprinted = not any(re.search(r"<(?:picture_text|table)\b", m[2], re.I) for m in core._FIG.finditer(value))
                if printed and not doclike and lettering.photo(value):
                    pass
                elif printed and not doclike and not unprinted and lettering.whole(value) and _page_covers(value, tag):
                    value = lettering.add(value, tag, body)
                elif printed and not doclike and (unprinted or _page_covers(value, tag)):
                    value = tag
                value = lettering.described(value, tag)
            else:
                value = _read_into(tag, normalized, merged, verdict)
            if every and _DEDUP_TABLES == "1":
                value = _without_held_tables(value, native[n-1])
            edits[n-1].append((a, b, _worded(value)))
    if again is not None and every:
        slots = {(n, spans[n, i][0]): (n, i) for n, i in spans}
        seen = {(i["page"], i["figure"]): second for i, _, second, _ in readings if second is not None}
        wanted = {k: hashes[k] for n, changes in edits.items() for a, _, value in changes
                  if (k := slots[n + 1, a]) not in seen and _MINOR not in attributes[k] and lettering.unsure(value)
                  and hashes[k] not in paned}
        seen.update({k: text for k, (text, _) in _look_again(again, wanted, source, info).items()})
        firsts = {(i["page"], i["figure"]): normalize(text) for i, text, _, _ in readings if text}
        def looked(value, k):
            second = None if hashes[k] in paned else seen.get(k)
            other = normalize(second) if second else ""
            for look in (other, codes.print_only(normalize(last.get(k, ("", False))[0]))):
                if look and (picked := codes.pick(value, look, body)) != value:
                    return picked
            if not (other and lettering.unsure(value)):
                return value
            return lettering.charted(lettering.more(value, other, body), firsts.get(k, ""), other)

        def open_to_doubt(value, k):
            other = normalize(seen[k]) if seen.get(k) else ""
            return (_MINOR not in attributes[k] and codes.doubted(value, other) and not (other and codes.disproved(value, other))
                    and codes.titled(render.rgb(source(*k))))
        doubted = {k: hashes[k] for n, changes in edits.items() for a, _, value in changes if open_to_doubt(value, k := slots[n + 1, a])}
        last = _look_again(third, doubted, source, info) if third is not None and doubted else {}
        for n, changes in edits.items():
            changes[:] = [(a, b, looked(value, slots[n + 1, a])) for a, b, value in changes]
    pages = native.copy()
    for n, changes in edits.items():
        cells = [(m.start(), -1 if m[1] else 1) for m in re.finditer(r"<(/?)t[dh]\b", native[n], re.I)]
        for a, b, value in sorted(changes, key=lambda c: c[0], reverse=True):
            if sum(step for at, step in cells if at < a) > 0 and len(core.blocks(value)) > 1:
                value = _in_cell(value)
            pages[n] = pages[n][:a] + value + pages[n][b:]
    return _without_duplicate_attachments(pages, resolver) if edits else pages


_DOLLARS = re.compile(r"[ \t]*(?<!\\)\$\$[ \t]*")


def _in_order(page):
    def paired(c):
        if c[1].lower() != "picture_text":
            return c[0]
        a, b = c[0].index(">") + 1, c[0].rindex("</")
        words = c[0][a:b]
        if len(_DOLLARS.findall(words)) % 2:
            words = "\n".join(_DOLLARS.sub(" ", v).strip() if len(_DOLLARS.findall(v)) % 2 else v for v in words.split("\n"))
        return c[0][:a] + marks.uncoded(words) + c[0][b:]

    def ordered(m):
        figure = m[0].replace(m[2], marks._HOLLOW.sub("", core._CHILD.sub(paired, m[2]))) if re.search(r"\$\$|```|~~~", m[2]) else m[0]
        names = [c[1].lower() for c in core._CHILD.finditer(m[2])]
        late = names[names.index("picture_description") + 1:] if "picture_description" in names else []
        return core.merge_figure(figure, "") if set(late) - {"figcaption"} else figure
    page, code = core._FIG.sub(ordered, page), []
    return salvage._unmask(salvage._footnotes(salvage._mask(page, salvage._FENCES, code, 0xE000)), code, 0xE000) if "<footnote" in page else page


def _preserve_unmatched(pages, info, *, untouched=(), keep=False):
    result = []
    for n, page in enumerate(pages, 1):
        if n in untouched:
            result.append(page)
            continue
        slots = figvlm._plan(page, False)
        for i, ((a, b), attrs, inner, _) in reversed(list(enumerate(slots, 1))):
            if core._TYPE.search(attrs) or not figvlm._A_KIND.search(attrs):
                continue
            if core._CHILD.search(inner):
                value = core.merge_figure(page[a:b], "")
            elif "<" not in inner:
                key = f"p{n}f{i}"
                info.setdefault("unmatched_figures", {})[key] = page[a:b]
                label = " ".join(inner.replace("--", "-").replace(">", "").split())
                info["warnings"].append(f"No unambiguous page match for figure {key}. Native reference preserved.")
                if keep:
                    continue
                value = f"<!-- atparser figure {key}{': ' + label if label else ''} -->"
            else:
                continue
            page = page[:a] + value + page[b:]
        result.append(page)
    return result


def _pages(path, fmt, native, resolver, reader, info):
    with ExitStack() as scratch:
        return _read_pages(path, fmt, native, resolver, reader, info, scratch)


def _read_pages(path, fmt, native, resolver, reader, info, scratch):
    printed = {}

    def inputs():
        for n, im in enumerate(render.pages(path, fmt, native, resolver, info, scratch), 1):
            if im is None:
                groups[n].append("")
                info["warnings"].append(f"Page {n} could not be drawn. It has the text of the file and the readings of its own pictures.")
                continue
            if fmt != "pdf" and "hires" in im.info:
                printed.setdefault("pdf", (im.info["hires"].path, max(im.size)))
            page = im.info.get("native_page", n)
            item = {"page": page, "rendered_page": n}
            if fmt in {"epub", "html", "md"} and "native_blocks" in im.info:
                item["native_blocks"] = tuple(im.info["native_blocks"])
            yield item, im

    groups, physical = defaultdict(list), defaultdict(list)
    retry = native if info.get("mode") == "page_hybrid" or fmt in render.RASTERS and _ONE_PICTURE == "1" else None
    for item, text in _predict(reader, inputs(), info, native=retry):
        groups[item["page"]].append(text)
        physical[item["page"]].append((item.get("native_blocks"),text))
    ocr = ["\n\n".join(filter(None, groups[n])) for n in range(1, max(groups, default=0) + 1)]
    if fmt == "pdf" and retry is not None:
        ocr = _scanned(ocr, native, resolver)
    if fmt in render.RASTERS and info.get("mode") == "page_hybrid":
        ocr = _file_looks(ocr, path, fmt, native, resolver, reader, info)
    own = os.environ.get("ATPARSER_PAGE_FALLBACK", "all")
    near = render.Close(reader)
    again = (pose.second(render.Close(reader, render.on_page), ocr, native, _UNSAFE)
             if retry is not None and fmt not in render.RASTERS and own == "all" and _LOOKS == "2" else None)
    third = pose.second(render.Close(reader, codes.view), ocr, native, _UNSAFE) if again is not None else None
    memo, known, picture_mode = {}, None, None
    if retry is not None and fmt not in render.RASTERS and own == "all" and _KNOWN == "1":
        renderer = info.get("renderer")
        known = _pictures(list(native), resolver, pose.second(near, ocr, native, _UNSAFE), info, memo=memo, again=again)
        picture_mode = known
        info["renderer"] = renderer
        known = [page if 'data-ocr="needed"' in page else read for page, read in zip(native, known)]

    def with_drawings(pages):
        if retry is None or own != "all" or not (fmt in render.DOCS or fmt in printweb.FORMATS or fmt in drawn.SLIDES):
            return pages
        return drawn.add(path, fmt, list(pages), reader, info, _predict, normalize, pdf=printed["pdf"][0] if printed.get("pdf") and fmt != "pdf" else None)

    if not any(ocr):
        return with_drawings(picture_mode) if known is not None else native
    result = merge(fmt, _without_duplicate_attachments(native, resolver), ocr, physical=physical,
                   pdf=(printed["pdf"][0] if printed else path if fmt == "pdf" and _PDFSHEET == "1" else None)
                   if core._BODY_POLICY == "novel" else None, known=known,
                   drawn=(core._BODY_POLICY == "novel" and info.get("renderer") == "logical"
                          and fmt in (render.OFFICE | render.DOCS)),
                   logical=info.get("renderer") == "logical" and _LOGICAL_TEXT != "1", path=path)
    if known is not None and _ECHO == "1":
        result = _drop_echoes(result, known)
    if known is not None and drawn._KEEP_NATIVE == "1":
        reread = fmt in render.DOCS - {"hwp"} or fmt in printweb.FORMATS or fmt in drawn.SLIDES
        result = [page if 'data-ocr="needed"' in source else page_ for page, source, page_ in
                  zip(result, native, _only_new_words(result, native, reread))] if len(result) == len(native) else result
    if result == native and known is None:
        return result
    untouched = {i for i, text in enumerate(ocr, 1) if not text} if fmt == "pdf" else set()
    if retry is not None and fmt not in render.RASTERS and own in ("1", "all"):
        before = len(info["readings"])
        if own == "all":
            result = _link_by_label(result)
        result = _pictures(list(result), resolver, pose.second(near, ocr, native, _UNSAFE) if own == "all" else near, info, only_open=own == "1",
                           every=own == "all", skip=untouched, memo=memo, again=again, third=third)
        info["picture_fallbacks"] = len(info["readings"]) - before
    if known is not None and _GUARD == "1" and len(known) == len(result):
        result = [r if 'data-ocr="needed"' in n else _never_less(r, k, n)
                  for r, k, n in zip(result, known, native)]
        info["picture_mode_pages"] = [i for i, (r, k) in enumerate(zip(result, known), 1) if r is k]
    if fmt == "pdf" and retry is not None and own == "all":
        result = _fit_levels(_same_levels(list(result), native, picture_mode), native)
    printed_office = fmt in (render.DOCS - {"pdf"}) | (render.OFFICE - {"csv"})
    drawn_by_us = fmt in render.FLOW and (fmt == "md" or os.environ.get("ATPARSER_FLOW_PICTURES", "1") == "1")
    if retry is not None and own == "all" and fmt == "pdf" and _UNLOCATED == "1":
        result = _unlocated(list(result), path, native, picture_mode)
    if retry is not None and own == "all" and _KNOWN_PICTURES == "1" and (printed_office or drawn_by_us):
        result = _no_new_pictures(list(result), picture_mode)
    result = with_drawings(result)
    if retry is not None and own == "all" and printed_office:
        result = lettering.charts(result, native, printed["pdf"][0] if printed.get("pdf") else None)
    if retry is not None and own == "all" and fmt not in render.RASTERS:
        result = formulas.once(list(result), known if known is not None else native)
        result = votes.apply(list(result), native, [text for n in sorted(physical) for _, text in physical[n]], votes.DOCUMENT.get())
    return _preserve_unmatched(list(map(_in_order, result)), info, untouched=untouched, keep=own == "all" and _KEEP_BARE == "1")


def _missing_programs(mode):
    out = []
    missing = [t for t in ("pdftoppm", "pdfinfo", "pdftotext", "pdfimages") if not shutil.which(t)]
    if missing:
        out.append("Poppler tools not found (%s): install poppler-utils; PDF pages cannot be rendered or checked without them" % ", ".join(missing))
    if mode == "page_hybrid" and not render.soffice():
        out.append("LibreOffice not found: install it or set ATPARSER_SOFFICE; office documents cannot be rendered as pages")
    return out


def convert_with_ocr(path, out_dir, page_md, fmt, cfg, log, trace, mode, model):
    from ..convert import _native

    start = time.monotonic()
    name, path, out = Path(path).stem, Path(path).resolve(), Path(out_dir)
    stem = path.stem
    cm = nullcontext(model) if isinstance(model, MOPD) else MOPD(model)
    info = {"mode": mode, "model": "page-ocr", "readings": [], "warnings": []}
    info["warnings"] += _missing_programs(mode)
    with cm as reader, tempfile.TemporaryDirectory(prefix="atparser_native_") as tmp:
        root = Path(tmp)
        marked = root / "pages.marked"
        token = figvlm.media.set({})
        try:
            from .. import structure as _st
            if _st.context_marks(cfg):
                cfg = dict(cfg or {}, _context_later=True)

            def parse(folder, mark):
                folder.mkdir(exist_ok=True)
                state = figvlm.small.set({"mark": mark, "left out": 0})
                try:
                    doc, page_mds, stats = _native(str(path), str(folder), str(marked), fmt, cfg, None, None if mark else trace, False)
                    md = (folder / f"{stem}.md").read_text(encoding="utf-8")
                    pages = _sources(page_mds, marked.read_text(encoding="utf-8"), md, render.ALIASES.get(stats["format"], stats["format"]))
                    return doc, stats, md, pages, figvlm.small.get()["left out"]
                finally:
                    figvlm.small.reset(state)
            doc, stats, md, native, small = parse(root, False)
            fmt = render.ALIASES.get(stats["format"], stats["format"])
            if small:
                try:
                    pages = parse(root / "small", True)[3]
                except Exception as e:  # noqa: BLE001
                    pages = []
                    info["warnings"].append(f"Small pictures left out: {type(e).__name__}")
                native = _with_small_pictures(native, pages) if len(pages) == len(native) else native
            if fmt == "pdf":
                native = finish.whole_pages(path, native)
            resolver = render.Resolver(path, fmt, native)
            parsed = votes.DOCUMENT.set(doc if votes.checked(fmt, _st._FMT[0]) else None)
            try:
                if mode == "image" and fmt not in render.RASTERS:
                    result = _pictures(native, resolver, render.Close(reader), info)
                else:
                    result = _pages(path, fmt, native, resolver, reader, info)
                    if fmt in render.RASTERS:
                        result = [docpic.file(page) for page in result]
                result = finish.title_first(finish.picture_bullets(finish.letters(_without_ornaments(result), resolver), resolver))
                if mode == "page_hybrid":
                    result = saying.add(result, fmt, resolver, reader, info)
            finally:
                votes.DOCUMENT.reset(parsed)
                resolver.close()
        finally:
            figvlm.media.reset(token)

        if fmt in render.RASTERS or len(result) == len(native):
            result = [listlevels.page(v) if fmt in render.RASTERS or scan_placeholder(native[i]) else v for i, v in enumerate(result)]
        result = pictitle.captions(pictitle.below(pictitle.titles(respell.pages([values.finish(page) for page in result], native)), native))
        result = cards.pages(result, mode)
        info["pages"] = result
        doc["mopd"] = info
        if stats.get("context_mark"):
            from .. import slidectx
            result = [s for _, s in slidectx.put(list(enumerate(result, 1)), stats.pop("context_mark"))]
        if stats.get("context_mark_sheets"):
            from ..formats import sheetmark
            result = sheetmark.put(result, stats.pop("context_mark_sheets"))
        pages = list(enumerate(result, 1))
        final = md if result == _without_ornaments(native) and _MINOR not in md else "\n\n".join(s.strip("\n") for s in result if s.strip()) + "\n"
        out.mkdir(parents=True, exist_ok=True)
        (out / f"{name}.md").write_text(final, encoding="utf-8")
        (out / f"{name}.json").write_text(json.dumps(doc, ensure_ascii=False, indent=2), encoding="utf-8")
        if page_md:
            Path(page_md).write_text("\n\n".join(f"<!-- page {n} -->\n{s}" for n, s in pages) + "\n", encoding="utf-8")
        tracefile = root / f"{stem}.trace.json"
        if tracefile.is_file():
            shutil.copyfile(tracefile, out / f"{name}.trace.json")
    stats.update(mode=mode, secs=round(time.monotonic() - start, 3), renderer=info["renderer"],
                 readings=len(info["readings"]), accepted=sum(int(r["accepted"]) for r in info["readings"]),
                 mopd_warnings=info["warnings"], merged_pages=len(pages))
    if log:
        log(stats)
    return doc, pages, stats
