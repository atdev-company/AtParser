"""Resolves embedded and document-local images."""
from __future__ import annotations

import base64
import html
import hashlib
from contextlib import contextmanager, nullcontext
from io import BytesIO
from itertools import count
from pathlib import Path
import os
import re
import shutil
import subprocess
import tempfile
from urllib.parse import unquote, urlsplit
import zipfile
import zlib

import numpy as np
from PIL import Image, ImageChops, ImageFile, ImageFilter, ImageOps

from .. import figvlm, svgpic
from . import docpic, flow_render, letters, metafile, odfprint, tiles

_DECODERS = ("PNG", "JPEG", "WEBP", "GIF", "BMP", "TIFF", "ICO")
RASTERS = {"png", "jpg", "gif", "bmp", "tif", "webp"}
FLOW = {"html", "epub", "md", "txt", "eml", "msg"}
OFFICE = {"ppt", "pptx", "odp", "ods", "xlsx", "xls", "csv"}
DOCS = {"doc", "docx", "odt", "rtf", "hwp", "hwpx", "pdf"}
ALIASES = {"jpeg": "jpg", "tiff": "tif", "htm": "html", "xhtml": "html", "markdown": "md",
           "xlsm": "xlsx", "tsv": "csv", "ott": "odt", "otp": "odp", "ots": "ods", "hwp3": "hwp"}


_SHOWN = re.compile(r"""(<image\b[^>]*?\shref=["']|<image\b[^>]*?\sxlink:href=["'])([^"']+)""", re.I)

LARGEST = 8000


@contextmanager
def _opened(source):
    before, ImageFile.LOAD_TRUNCATED_IMAGES = ImageFile.LOAD_TRUNCATED_IMAGES, True
    try:
        with Image.open(source, formats=_DECODERS) as im:
            yield im
    finally:
        ImageFile.LOAD_TRUNCATED_IMAGES = before


def _ground(im):
    shown = im.getchannel("A").point(lambda a: 255 * (a > 127))
    if shown.histogram()[0] < .1 * im.width * im.height:
        return "white"
    levels = im.convert("L").histogram(ImageChops.subtract(shown, shown.filter(ImageFilter.MinFilter(3))))
    return "#767676" if sum(levels[225:]) > .4 * sum(levels) else "white"


def _seen(im):
    if im.width * im.height > LARGEST ** 2:
        im.thumbnail((LARGEST, LARGEST))
    im = ImageOps.exif_transpose(im)
    if im.mode[0] in "IF":
        values = np.nan_to_num(np.asarray(im).astype("float32")).clip(0)
        im = Image.fromarray((values * (255 / (values.max() or 1))).astype("uint8"))
    if not im.has_transparency_data:
        return im.convert("RGB")
    im = im.convert("RGBA")
    page = Image.new("RGB", im.size, _ground(im))
    page.paste(im, mask=im.getchannel("A"))
    return page


def rgb(raw):
    with _opened(BytesIO(raw)) as im:
        return _seen(im)


def picture(raw):
    try:
        return rgb(raw) if raw else None
    except Exception:  # noqa: BLE001
        return None


def room_for_letters(im):
    return min(im.size) >= 5 and max(im.size) <= 190 * min(im.size)


_ENLARGE = os.environ.get("ATPARSER_PIC_ENLARGE", "1")
_LETTERS = os.environ.get("ATPARSER_PIC_LETTERS", "1")
FACTOR, LONG = 4, 1800
SMALL = 1000


_TABLES = os.environ.get("ATPARSER_PIC_TABLES", "1")
PRINT, MARGIN = 18, 120


def open_table(im):
    lines = letters.table_lines(im)
    pixels = docpic.Pixels(im)
    if not lines or pixels.fills()[1] >= .1:
        return False
    gray = pixels._array().mean(-1).astype(np.float32)
    return not docpic._straight(gray.T, .3 * len(gray)) and len(docpic._straight(gray, .5 * len(gray.T))) < lines / 2


def _resized(im, k):
    return im.resize((max(1, round(im.width * k)), max(1, round(im.height * k))), Image.LANCZOS)


def _on_white(im, size, left):
    sheet = Image.new("RGB", size, "white")
    sheet.paste(im, (left, MARGIN))
    return sheet


def enlarged(im, side=LONG, factor=FACTOR):
    k = min(factor, side / max(im.size))
    if _ENLARGE != "1" or k <= 1.05:
        return im
    high = letters.height(im)
    if _LETTERS == "1" and not high:
        return im
    if _TABLES == "1" and high and open_table(im):
        if min(k, PRINT / high) > 1.02:
            im = _resized(im, min(k, PRINT / high))
        return _on_white(im, (im.width + 2 * MARGIN, im.height + 2 * MARGIN), MARGIN)
    return _resized(im, k)


def on_page(im):
    w, h = 1273, 1800
    im = _resized(im, min((w - 2 * MARGIN) / im.width, (h - 2 * MARGIN) / im.height, 3))
    return _on_white(im, (w, h), (w - im.width) // 2)


class Close:
    def __init__(self, reader, view=enlarged):
        self._reader, self._view = reader, view

    @property
    def batch_size(self):
        return self._reader.batch_size

    def read(self, images):
        return self._reader.read([self._view(im) for im in images])


class Resolver(figvlm._Resolver):
    def __init__(self, path, fmt, pages=()):
        super().__init__(str(Path(path).resolve()), fmt)
        self._converted = None
        self._inline = set()
        self.duplicates = set()
        self.drawings = {k: v for k, v in (figvlm.media.get() or {}).items() if k.startswith("svg:")}
        self._drawn = {}
        self._pages, self._metafiles = pages, {}

    def close(self):
        for reader in (self._pdf, self._zip, self._ole):
            if reader:
                reader.close()
        self._pageimg.clear()

    def _file_ref(self, src):
        if src.startswith("data:image/") and len(src) < 2 * figvlm.MAX_BYTES:
            return super()._file_ref(src)
        if self.fmt not in {"html", "md"}:
            return None
        url = urlsplit(src)
        base = Path(self.path).parent
        candidate = Path(unquote(url.path))
        if url.scheme or url.netloc or candidate.is_absolute():
            return None
        full = (base / candidate).resolve()
        if full.is_relative_to(base) and full.is_file() and full.stat().st_size <= figvlm.MAX_BYTES:
            return full.read_bytes()
        return None

    def _msg_image(self, src):
        import olefile
        from ..formats.mail import _norm_cid, _prop
        with olefile.OleFileIO(self.path) as msg:
            for names in msg.listdir(streams=False, storages=True):
                if len(names) != 1 or not names[0].startswith("__attach_version1.0_"):
                    continue
                key = names[0] + "/"
                name = _prop(msg, key, "3707") or _prop(msg, key, "3704") or _prop(msg, key, "3001")
                if ((src.startswith("cid:") and _norm_cid(src) == _norm_cid(_prop(msg, key, "3712")))
                        or (src.startswith("att:") and src[4:] == name)):
                    return _prop(msg, key, "3701", ("0102",))
        return None

    def _binary_image(self, src):
        media_map = figvlm.media.get() or {}
        src = media_map.get(src, src)
        if isinstance(src, bytes):
            return src
        if src in media_map:
            return media_map[src]
        from ..formats.legacy import TARGET
        if self._converted is None:
            self._converted = {}
            with tempfile.TemporaryDirectory(prefix="atparser_media_") as tmp:
                ext = TARGET[self.fmt][0]
                media = export(self.path, self.fmt, Path(tmp), ext)
                if not media:
                    return None
                with zipfile.ZipFile(media) as z:
                    members = [i for i in z.infolist() if "/media/" in i.filename]
                    total = 0
                    for i in members:
                        if i.file_size > figvlm.MAX_BYTES or total + i.file_size > 200*1024*1024:
                            continue
                        total += i.file_size
                        self._converted[i.filename] = z.read(i)
        return self._converted.get(src)

    def __call__(self, tag, page):
        src = figvlm._A_SRC.search(tag)
        src = html.unescape(src[1]) if src else ""
        if src not in self.drawings:
            raw = self._stored(tag, page, src)
            if metafile.kind(raw):
                return self._metafile(raw) or raw
            entry = svgpic.of_file(raw) if raw and svgpic.is_svg(raw) else None
            if entry is None:
                return raw
            self.drawings[src] = entry
        if src not in self._drawn:
            from . import printweb
            todo = [k for k in self.drawings if k not in self._drawn]
            self._drawn.update(zip(todo, printweb.drawings([self._with_files(self.drawings[k], page) for k in todo])))
        return self._drawn[src]

    def _metafile(self, raw):
        key = lambda raw: hashlib.sha1(raw).digest()  # noqa: E731
        if key(raw) not in self._metafiles:
            todo = {key(raw): metafile.kind(raw)}
            for n, md in enumerate(self._pages, 1):
                for _, attrs, _, _ in figvlm._plan(md, False):
                    src = figvlm._A_SRC.search(attrs)
                    other = self._stored(attrs, n, html.unescape(src[1])) if src else None
                    if metafile.kind(other) and key(other) not in self._metafiles:
                        todo[key(other)] = metafile.kind(other)
            self._metafiles.update(zip(todo, metafile.draw(list(todo.values()))))
        return self._metafiles.get(key(raw))

    def _with_files(self, entry, page):
        def one(m):
            raw = None if m[2].startswith(("data:", "#")) else self._stored(f'data-src="{m[2]}"', page, html.unescape(m[2]))
            return m[1] + "data:image/png;base64," + base64.b64encode(raw).decode() if raw else m[0]
        return dict(entry, svg=_SHOWN.sub(one, entry["svg"]))

    def _stored(self, tag, page, src):
        try:
            if self.fmt in RASTERS:
                return Path(self.path).read_bytes()
            if self.fmt in {"msg", "eml"} and src.startswith(("cid:", "att:")):
                raw = self._msg_image(src) if self.fmt == "msg" else self._mail(src)
                if raw:
                    key = hashlib.sha256(raw).digest()
                    if src.startswith("cid:"):
                        self._inline.add(key)
                    elif key in self._inline:
                        self.duplicates.add(src)
                        return b""
                return raw
            if self.fmt in {"doc", "ppt", "xls"} and not src.startswith("data:"):
                return self._binary_image(src)
            if self.fmt == "pdf":
                bbox = figvlm._A_BBOX.search(tag)
                if not bbox:
                    return None
                rect = tuple(map(float, bbox[1].split(",")))
                if len(rect) != 4 or not (0 <= rect[0] < rect[2] <= 1 and 0 <= rect[1] < rect[3] <= 1):
                    return None
                if len(self._pageimg) >= 2:
                    self._pageimg.clear()
                return self._pdf_crop(page, rect)
            return self.bytes_for(tag, page)
        except Exception:  # noqa: BLE001
            return None


_ODFPRINT = os.environ.get("ATPARSER_ODF_PRINT", "1")


def soffice():
    from ..formats.legacy import SOFFICE
    binary = os.environ.get("ATPARSER_SOFFICE") or shutil.which("soffice") or SOFFICE
    return binary if os.path.isfile(binary) else None


def export(path, fmt, target, ext="pdf", binary=None):
    binary = binary or soffice()
    if not binary or not os.path.isfile(binary):
        return None
    source = target / ("source." + fmt)
    output = source.with_suffix("." + ext)
    shutil.copyfile(path, source)
    if fmt == "odt" and _ODFPRINT == "1":
        odfprint.repair(source)
    try:
        subprocess.run([binary, "--headless", "--norestore", "--nodefault",
                        "-env:UserInstallation=" + (target / "profile").as_uri(),
                        "--convert-to", ext, "--outdir", str(target), str(source)],
                       timeout=180, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    except (subprocess.SubprocessError, OSError):
        return None
    return output if output.is_file() and output.stat().st_size else None


def pdf_images(path):
    path = str(Path(path).resolve())
    try:
        info = subprocess.check_output(["pdfinfo", path], timeout=60, env=dict(os.environ, LC_ALL="C"))
    except subprocess.SubprocessError:
        info = b""
    match = re.search(rb"^Pages:\s+(\d+)", info, re.M)
    for n in range(1, int(match[1] if match else 1) + 1):
        try:
            im = rgb(subprocess.check_output(["pdftoppm", "-png", "-scale-to", "1800", "-f", str(n),
                                              "-l", str(n), "-singlefile", path], timeout=120)) if match else None
        except (subprocess.SubprocessError, Image.UnidentifiedImageError):
            im = None
        if im:
            im.info["hires"] = tiles.PdfView(path, n, im.size)
        yield im


def _scratch(scratch):
    temp = tempfile.TemporaryDirectory(prefix="atparser_print_")
    return temp if scratch is None else nullcontext(scratch.enter_context(temp))


def _frames(path, several, stats):
    good, error = 0, None
    for n in count() if several else range(1):
        page = None
        with _opened(path) as im:
            try:
                im.seek(n)
            except EOFError:
                break
            except Exception as e:  # noqa: BLE001
                error = error or e
                stats["warnings"].append(f"The picture file is broken from page {n + 1} on.")
                break
            try:
                page = _seen(im)
                good += 1
            except Exception as e:  # noqa: BLE001
                error = error or e
        yield page
    if error and not good:
        raise error


def pages(path, fmt, native, resolver, stats, scratch=None):
    if fmt == "pdf":
        stats["renderer"] = "pdf"
        yield from pdf_images(path)
        return
    if fmt in RASTERS:
        stats["renderer"] = "image"
        for page_im in _frames(path, fmt == "tif", stats):
            if page_im is None:
                yield None
                continue
            if max(page_im.size) < SMALL:
                page_im = enlarged(page_im)
            else:
                page_im.info["raster"] = True
            yield page_im
        return
    if fmt in (OFFICE | DOCS) - {"csv"}:
        with _scratch(scratch) as temp:
            pdf = export(path, fmt, Path(temp))
            if pdf:
                stats["renderer"] = "libreoffice"
                yield from pdf_images(pdf)
                return
        stats["warnings"].append("Office PDF export unavailable. Rendered logical pages from native content.")
        if os.environ.get("ATPARSER_REQUIRE_PRINT") == "1":
            raise RuntimeError(f"ATPARSER_REQUIRE_PRINT: {fmt} fell back to the logical renderer (no LibreOffice export)")
    stats["renderer"] = "logical"
    yield from flow_render.render(path, fmt, native, resolver)
