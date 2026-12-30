"""Handles the title of a picture that is a document."""
import os
import re

from . import core

_ON = os.environ.get("ATPARSER_PIC_TITLE", "0") == "1"
LETTERS = 80
_TITLED = re.compile(r'(<figure\b[^>]*data-kind="image"[^>]*>\s*</figure>\s*\n\n)([^\n<$`|#]+)(\n\n+)(?=\s*(?:<table|\$\$|```))')
_NO_TITLE = re.compile(r".*[.!?。？！:：;,]\s*|\W*|[(（\[].*", re.S)
_CAPTION = re.compile(r"\s*(?:(?:그림|사진|도표|표|Figure|Fig\.?|Table|Image|図|表|图|写真)\s*[\d<\[(].*|<!--.*-->\s*)", re.S | re.I)
_HEADING = re.compile(r"^(#{1,6}) ", re.M)


def _closes_section(rest):
    for block in core.blocks(rest)[1:]:
        kind = core.kind(block)
        if kind == "heading":
            return True
        if kind != "figure" and not _CAPTION.fullmatch(block):
            return False
    return True


def titles(pages):
    if not _ON:
        return pages
    result, level = [], 0
    for page in pages:
        out, at = [], 0
        for m in _TITLED.finditer(page):
            line = m[2].strip()
            if len(line) > LETTERS or _NO_TITLE.fullmatch(line) or not any(c.isalpha() for c in line) or not _closes_section(page[m.end():]):
                continue
            above = _HEADING.findall(page[:m.start()])
            depth = min(6, (len(above[-1]) if above else level) + 1)
            out += [page[at:m.end(1)], "#" * depth, " ", line, m[3]]
            at = m.end()
        own = _HEADING.findall(page)
        level = len(own[-1]) if own else level
        result.append("".join(out) + page[at:])
    return result


_BELOW = os.environ.get("ATPARSER_PIC_LEVEL", "title")


def _depth(block):
    return len(block) - len(block.lstrip("#"))


def below(pages, native):
    if _BELOW == "0" or len(pages) != len(native):
        return pages
    split = [core.blocks(page) for page in native]
    own = [b for page in split for b in page if core.kind(b) == "heading"]
    levels = [_depth(b) for b in own]
    if not levels or levels[0] != 1 or levels.count(1) != 1 or len(levels) < 2:
        return pages
    known = {core.norm(b) for b in own}
    result, section, titled = [], 1, False
    for page, source in zip(pages, split):
        parts, k = core.blocks(page), 0
        read = any(core.norm(line) for line in core.body_lines("\n\n".join(source)))
        while k < len(parts):
            if core.kind(parts[k]) != "heading":
                k += 1
                continue
            if core.norm(parts[k]) in known:
                section, titled, k = _depth(parts[k]), True, k + 1
                continue
            run = [k]
            for i in range(k + 1, len(parts)):
                if core.kind(parts[i]) == "heading":
                    if core.norm(parts[i]) in known:
                        break
                    run.append(i)
            shift = max(0, (section if _BELOW == "section" else 1) + 1 - min(_depth(parts[i]) for i in run)) if titled and read else 0
            for i in run if shift else ():
                parts[i] = "#" * min(6, _depth(parts[i]) + shift) + parts[i].lstrip("#")
            k = run[-1] + 1
        new = "\n\n".join(parts)
        result.append(new if new != "\n\n".join(core.blocks(page)) else page)
    return result


_CAPTIONED = os.environ.get("ATPARSER_PIC_CAPTION", "1") == "1"
_OVER_TABLE = re.compile(r"(<figure\b[^>]*data-kind=\"image\"[^>]*>[^<]*</figure>\s*\n\n)([^\n<`|#$]+)\n\s*\n(<table\b[^>]*>)(?!\s*<caption)")


def captions(pages):
    def put(m):
        line = m[2].strip()
        if len(line) > LETTERS or _NO_TITLE.fullmatch(line) or not any(c.isalpha() for c in line):
            return m[0]
        return f"{m[1]}{m[3]}\n<caption>{line}</caption>"
    return [_OVER_TABLE.sub(put, page) for page in pages] if _CAPTIONED else pages
