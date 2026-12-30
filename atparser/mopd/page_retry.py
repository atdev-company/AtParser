"""Bounded retries of whole-page readings."""
from collections import Counter
import re

from PIL import Image

from . import salvage, tiles
from .core import _FIG, blocks, kind, norm

_PRINTED = re.compile(r"<(picture_text|table)\b[^>]*>.*?</\1\s*>", re.S | re.I)
_ORNAMENT = re.compile(r"<figure\b[^>]*\bdata-minor=[^>]*>.*?</figure>", re.S)
_DETAIL = re.compile(r'data-type=["\'](?:\w+_chart|infographic|diagram|screenshot\w*)["\']', re.I)


def _content(value):
    return " ".join(value.split())


def _gap(raw, source):
    if not _FIG.search(source):
        return None
    src, scan = blocks(source), blocks(raw)
    words = {"heading", "text", "list"}
    keys = [norm(b) if kind(b) in words else "" for b in src]
    observed = [norm(b) if kind(b) in words else "" for b in scan]
    counts, seen = Counter(keys), Counter(observed)
    positions = {
        key: i
        for i, key in enumerate(observed)
        if len(key) >= 4 and not key.isdecimal() and seen[key] == counts[key] == 1
    }
    candidates = []
    for i in range(1, len(src) - 1):
        if not _FIG.fullmatch(src[i].strip()):
            continue
        a, b = positions.get(keys[i - 1]), positions.get(keys[i + 1])
        if a is None or b is None:
            continue
        if b == a + 1:
            candidates.append((b, False))
        elif (
            b == a + 2
            and _FIG.fullmatch(scan[a + 1].strip())
            and _DETAIL.search(scan[a + 1])
            and not _PRINTED.search(scan[a + 1])
            and "<picture_description>" in scan[a + 1]
        ):
            candidates.append((a + 1, True))
    return candidates[0] if len(candidates) == 1 else None


def _better(first, second, source):
    target = _gap(first, source)
    if target is None:
        return False
    i, enrich = target
    old, new = blocks(first), blocks(second)
    if len(new) != len(old) + int(not enrich) or not _FIG.fullmatch(new[i].strip()):
        return False
    if len(_FIG.findall(second)) > len(_FIG.findall(source)):
        return False
    if not any(norm(m[0]) for m in _PRINTED.finditer(new[i])):
        return False
    if enrich:
        new[i] = _PRINTED.sub("", new[i])
        if re.sub(r">\s+<", "><", new[i]) != re.sub(r">\s+<", "><", old[i]):
            return False
        new[i] = old[i]
    else:
        new.pop(i)
    return list(map(_content, old)) == list(map(_content, new))


def _scale(raw, accepted, source, size):
    if not accepted:
        return 0.75 if raw and min(size) >= 512 else None
    if not source or max(size) >= 2560 or _gap(raw, source) is None:
        return None
    return min(4 / 3, 2560 / max(size))


def _views(reader, batch, pending):
    views = reader.read([batch[i][1].resize(size, Image.Resampling.LANCZOS) for i, _, size in pending])
    if len(views) != len(pending):
        raise RuntimeError("MOPD page retry count does not match the input batch")
    return zip(pending, views)


def _kept_view(view, unsafe):
    raw = view["raw"].strip()
    if not raw or unsafe.search(raw):
        return []
    return [dict(raw=raw, finish=view["finish"], violations=view.get("violations", []))]


def _truncated(result):
    return result["finish"] == "length" and result.get("retry", {}).get("finish") == "length_rescued"


def _source(item, native):
    index = item["page"] - 1
    source = _ORNAMENT.sub("", native[index]) if 0 <= index < len(native) else ""
    if item.get("native_blocks"):
        a, b = item["native_blocks"]
        source = "\n\n".join(blocks(source)[a:b])
    return source


def recover(reader, batch, results, native, allowed, unsafe):
    output = _scaled(reader, batch, results, native, allowed, unsafe)
    sources = [_source(item, native) for item, _ in batch]
    output = [_with_larger(r, source, unsafe) for r, source in zip(output, sources)]
    if not tiles.modes():
        return output
    return tiles.add(reader, batch, output, sources, allowed, unsafe)


def _with_larger(result, source, unsafe):
    larger = result.pop("larger", None)
    if larger is None:
        return result
    text = salvage.salvage(larger, source, unsafe)
    if not text or unsafe.search(text):
        return result
    merged, report = tiles.fuse(result["raw"].strip(), [tiles.without_mixed(text, source)], source, place=True)
    if report["changed"]:
        return dict(result, raw=merged, larger_view=report)
    return result


def _scaled(reader, batch, results, native, allowed, unsafe):
    pending, compact = [], []
    for i, ((item, im), result) in enumerate(zip(batch, results, strict=True)):
        if unsafe.search(result["raw"]):
            continue
        source = _source(item, native)
        scale = _scale(result["raw"].strip(), allowed(result), source, im.size)
        if scale:
            pending.append((i, source, tuple(max(1, round(v * scale)) for v in im.size)))
    if not pending:
        return results
    output = list(results)
    for (i, source, size), view in _views(reader, batch, pending):
        first = results[i]
        valid = allowed(first)
        use = allowed(view) and (not valid or _better(first["raw"], view["raw"], source))
        retry = dict(
            size=size,
            reason="missing_visual" if valid else "invalid",
            selected=use,
            first_accepted=valid,
            first_finish=first["finish"],
            finish=view["finish"],
            first_ntok=first.get("ntok"),
            ntok=view.get("ntok"),
        )
        output[i] = dict(view if use else first, page_retry=retry)
        if use and not valid:
            output[i]["larger"] = first
        if not use and not valid:
            output[i]["views"] = _kept_view(view, unsafe)
        if (
            not use
            and _truncated(first)
            and _truncated(view)
            and not unsafe.search(view["raw"])
            and min(batch[i][1].size) >= 896
        ):
            compact.append((i, None, tuple(round(v / 2) for v in batch[i][1].size)))
    if compact:
        for (i, _, size), view in _views(reader, batch, compact):
            retry = output[i]["page_retry"]
            use = allowed(view)
            retry["last_view"] = dict(size=size, finish=view["finish"], ntok=view.get("ntok"), selected=use)
            if use:
                retry["selected"] = True
                output[i] = dict(view, page_retry=retry, larger=output[i])
            else:
                output[i]["views"] = [*output[i].get("views", ()), *_kept_view(view, unsafe)]
    return output
