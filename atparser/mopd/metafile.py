"""Renders pictures stored as drawing commands."""
from __future__ import annotations

import os
import subprocess
import tempfile
import zlib
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops

ON = os.environ.get("ATPARSER_METAFILES", "1")
MOST = 300
DPI = 200


def kind(raw):
    if raw and raw[:2] == b"\x1f\x8b":
        try:
            raw = zlib.decompressobj(31).decompress(raw, 64 << 20)
        except zlib.error:
            return None
    if raw and raw[:4] == b"\x01\0\0\0" and raw[40:44] == b" EMF":
        return "emf", raw
    if raw and raw[:4] in (b"\xd7\xcd\xc6\x9a", b"\x01\0\x09\0", b"\x02\0\x09\0"):
        return "wmf", raw


def draw(files):
    from .render import soffice
    binary, files = soffice(), files[:MOST]
    if ON != "1" or not binary or not files:
        return [None] * len(files)
    with tempfile.TemporaryDirectory(prefix="atparser_metafile_") as tmp:
        tmp, names = Path(tmp), []
        for n, (ending, raw) in enumerate(files):
            names.append(tmp / f"{n}.{ending}")
            names[-1].write_bytes(raw)
        try:
            subprocess.run([binary, "--headless", "--norestore", "--nodefault", "-env:UserInstallation=" + (tmp / "profile").as_uri(), "--convert-to", "pdf", "--outdir", str(tmp), *map(str, names)],
                           timeout=120 + 2 * len(names), check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        except (subprocess.SubprocessError, OSError):
            pass
        return [_cut(p.with_suffix(".pdf")) for p in names]


def _cut(pdf):
    try:
        with Image.open(BytesIO(subprocess.check_output(["pdftoppm", "-png", "-r", str(DPI), "-singlefile", str(pdf)], timeout=120, stderr=subprocess.DEVNULL))) as im:
            im = im.convert("RGB")
    except (subprocess.SubprocessError, OSError, ValueError):
        return None
    box = ImageChops.difference(im, Image.new("RGB", im.size, "white")).getbbox()
    if box is None:
        return None
    out = BytesIO()
    im.crop((max(0, box[0] - 8), max(0, box[1] - 8), min(im.width, box[2] + 8), min(im.height, box[3] + 8))).save(out, "PNG")
    return out.getvalue()
