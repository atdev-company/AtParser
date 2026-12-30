"""Paginates native Markdown for printing."""
from __future__ import annotations

import html
import re
from functools import lru_cache
from typing import Callable, Iterator

from PIL import Image, ImageDraw, ImageFont

from .core import blocks, kind

_FIGURE = re.compile(r"<figure\b[^>]*>.*?</figure\s*>", re.S | re.I)
_TAG = re.compile(r"</?(?:table|tbody|thead|tfoot|tr|th|td|caption|p|span|div|strong|em|b|i|u|"
                  r"sup|sub|a|figure|figcaption|picture_text|picture_description|page_header|"
                  r"page_footer|page_number|footnote|checkbox_(?:un)?selected)\b[^>]*>", re.I)
_LINK = re.compile(r"(?<!!)\[([^\]\n]+)\]\([^()\n]*\)")
_PAD = 56


def _plain(md: str) -> str:
    md = re.sub(r"<br\s*/?>", "\n", md, flags=re.I)
    md = re.sub(r"<checkbox_selected>", "☑ ", md, flags=re.I)
    md = re.sub(r"<checkbox_unselected>", "☐ ", md, flags=re.I)
    return html.unescape(_LINK.sub(r"\1", _TAG.sub("", md)))


@lru_cache(maxsize=12)
def _font(size: int, bold: bool = False):
    weight = "Bold" if bold else "Regular"
    for family in (f"NotoSansCJK-{weight}.ttc", f"NanumGothic{weight}.ttf", "NanumGothic.ttf",
                   "malgun.ttf", "AppleSDGothicNeo.ttc", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(family, size)
        except OSError:
            pass
    return ImageFont.load_default()


@lru_cache(maxsize=8192)
def _advance(font, char: str) -> float:
    return font.getlength(char)


def _wrap(text, font, width):
    for line in text.expandtabs(4).split("\n"):
        start, last_space, length = 0, 0, 0
        for i, char in enumerate(line):
            w = _advance(font, char)
            if i > start and length + w > width:
                cut = last_space if last_space > start else i
                yield line[start:cut].rstrip()
                start = cut
                length = sum(_advance(font, c) for c in line[start:i])
            length += w
            if char.isspace():
                last_space = i + 1
        if start < len(line) or not line:
            yield line[start:]


class _Page:
    def __init__(self, fmt, page, resolve):
        self.number = page
        self.resolve = resolve
        self.index = 0
        self.size = (1272, 1800)
        if fmt in ("xlsx", "xls", "ods", "csv"):
            self.size = (1800, 1272)
        elif fmt in ("ppt", "pptx", "odp"):
            self.size = (1800, 1012)
        self.width = self.size[0] - 2 * _PAD
        self.bottom = self.size[1] - _PAD
        self._new()

    def _new(self):
        self.canvas = Image.new("RGB", self.size, "white")
        self.canvas.info["native_page"] = self.number
        self.draw = ImageDraw.Draw(self.canvas)
        self.y = _PAD

    def _room(self, required):
        if self.y > _PAD and self.y + required > self.bottom:
            yield self.canvas
            self._new()
        span = self.canvas.info.setdefault("native_blocks", [self.index, self.index+1])
        span[1] = self.index+1

    def text(self, value, size=26, bold=False):
        font = _font(size, bold)
        spacing = int(size * 1.55)
        for line in _wrap(value, font, self.width):
            yield from self._room(spacing)
            self.draw.text((_PAD, self.y), line, fill="black", font=font)
            self.y += spacing
        self.y += 12

    def figure(self, tag):
        raw = self.resolve(tag, self.number)
        if raw:
            from .render import rgb
            try:
                image = rgb(raw)
                scale = min(self.width / image.width, (self.bottom - _PAD) / image.height, 2)
                dims = (max(1, int(image.width * scale)), max(1, int(image.height * scale)))
                image = image.resize(dims, Image.Resampling.LANCZOS)
            except Exception:  # noqa: BLE001
                image = None
            if image is not None:
                yield from self._room(image.height)
                self.canvas.paste(image, ((self.size[0] - image.width) // 2, self.y))
                self.canvas.info.setdefault("figures", []).append(tag)
                self.y += image.height + 12
                return
        label = _plain(tag).strip()
        if label:
            yield from self.text(label)

    def table(self, md):
        from lxml import html as lh

        table = lh.fromstring(md, parser=lh.HTMLParser(no_network=True))
        for cap in table.xpath("./caption"):
            yield from self.text(cap.text_content(), bold=True)
        rows = table.xpath("./tr|./tbody/tr|./thead/tr|./tfoot/tr")
        if not rows:
            yield from self.text(_plain(md))
            return
        font = _font(21)
        maxcols = self.width // 86
        for row in rows:
            cells = row.xpath("./td|./th")
            for offset in range(0, len(cells), maxcols):
                strip = cells[offset:offset + maxcols]
                width = self.width // len(strip)
                lines = [list(_wrap(c.text_content().strip(), font, width - 12)) for c in strip]
                for index in range(max(map(len, lines))):
                    yield from self._room(36)
                    for column, cell in enumerate(strip):
                        x = _PAD + column * width
                        self.draw.rectangle((x, self.y, x + width, self.y + 36),
                                            fill="#eff2f5" if cell.tag == "th" else "white",
                                            outline="#999999")
                        if index < len(lines[column]):
                            self.draw.text((x + 5, self.y), lines[column][index], fill="black", font=font)
                    self.y += 36
                for cell in strip:
                    for figure in cell.iter("figure"):
                        yield from self.figure(lh.tostring(figure, encoding="unicode", with_tail=False))
        self.y += 14

    def block(self, block):
        typ = kind(block)
        if typ == "code":
            yield from self.text(block, 22)
            return
        if typ == "table":
            yield from self.table(block)
            return
        heading = re.match(r"^(#{1,6})[ \t]+", block)
        size = 46 - 3 * len(heading.group(1)) if heading else 26
        pos = heading.end() if heading else 0
        for match in _FIGURE.finditer(block):
            prefix = _plain(block[pos:match.start()]).strip()
            if prefix:
                yield from self.text(prefix, size, bool(heading))
            yield from self.figure(match.group(0))
            pos = match.end()
        rest = _plain(block[pos:]).strip()
        if rest:
            yield from self.text(rest, size, bool(heading))


def render(path: str, fmt: str, native: list[str],
           resolve: Callable[[str, int], bytes | None]) -> Iterator[Image.Image]:
    for index, md in enumerate(native, 1):
        page = _Page(fmt, index, resolve)
        for index_in_page, block in enumerate(blocks(md)):
            page.index = index_in_page
            yield from page.block(block)
        yield page.canvas
