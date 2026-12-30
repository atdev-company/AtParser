"""Prints web pages, book chapters and mail bodies to PDF."""
import glob
import math
import os
import posixpath
import re
import shutil
import subprocess
import tempfile
import zipfile
from pathlib import Path

from ..formats.html import decode

FORMATS = {"html", "epub", "eml", "msg"}
MAX_CHAPTERS = 12
TIMEOUT = 60
CSP = ('<meta http-equiv="Content-Security-Policy" content="default-src data: file:; script-src \'none\'; '
       'style-src \'unsafe-inline\' data: file:; img-src data: file:; font-src data: file:; connect-src \'none\'">')


def chrome():
    found = os.environ.get("ATPARSER_CHROME")
    if found and os.path.isfile(found):
        return found
    cached = sorted(glob.glob(os.path.expanduser(
        "~/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell")))
    return cached[-1] if cached else (shutil.which("chromium") or shutil.which("chromium-browser"))


def _guard(text, base=None):
    text = re.sub(r"(?is)<script\b.*?</script\s*>", "", text)
    head = CSP + (f'<base href="{Path(base).resolve().as_uri()}/">' if base else "")
    m = re.search(r"(?is)<head\b[^>]*>", text)
    return text[:m.end()] + head + text[m.end():] if m else head + text


def _print(markup, name, out):
    binary = chrome()
    html = out / f"{name}.html"
    html.write_text(markup, encoding="utf-8-sig")
    pdf = out / f"{name}.pdf"
    try:
        if binary:
            subprocess.run([binary, "--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage", "--disable-extensions",
                            "--host-resolver-rules=MAP * ~NOTFOUND", "--no-pdf-header-footer",
                            f"--print-to-pdf={pdf}", html.resolve().as_uri()],
                           capture_output=True, timeout=TIMEOUT, check=False)
        if not pdf.is_file() or not pdf.stat().st_size:
            from . import render
            sub = out / f"lo_{name}"
            sub.mkdir()
            made = render.export(str(html), "html", sub, binary=os.environ.get("ATPARSER_DRAWN_SOFFICE"))
            if made:
                shutil.copyfile(made, pdf)
    except (OSError, subprocess.SubprocessError):
        return None
    return pdf if pdf.is_file() and pdf.stat().st_size else None


def drawings(entries):
    from . import render
    if not entries:
        return []
    width, height = (math.ceil(max(e["size"][k] for e in entries)) for k in (0, 1))
    page = "".join(f"<style>{css}</style>" for css in dict.fromkeys(e["css"] for e in entries) if css)
    page += (f"<style>@page{{size:{width}px {height + 2}px;margin:0}}html,body{{margin:0!important;padding:0!important;background:#fff!important}}"
             ".atparser-drawing{overflow:hidden!important;break-after:page}.atparser-drawing:last-child{break-after:auto}</style>")
    body = "".join(f'<div class="atparser-drawing" style="width:{math.ceil(e["size"][0])}px;height:{math.ceil(e["size"][1])}px">{e["svg"]}</div>' for e in entries)
    result = [None] * len(entries)
    with tempfile.TemporaryDirectory(prefix="atparser_svg_") as temp:
        try:
            pdf = _print(_guard(f"<!DOCTYPE html><html><head>{page}</head><body>{body}</body></html>"), "drawings", Path(temp))
            info = subprocess.check_output(["pdfinfo", str(pdf)], timeout=TIMEOUT, env=dict(os.environ, LC_ALL="C")) if pdf else b""
            if (found := re.search(rb"^Pages:\s+(\d+)", info, re.M)) and int(found[1]) == len(entries):
                for n, e in enumerate(entries):
                    w, h = e["size"]
                    scale = min(render.LONG, max(render.LONG / 2, 2.4 * max(w, h))) / max(w, h)
                    result[n] = subprocess.check_output(["pdftoppm", "-png", "-r", f"{96 * scale:.3f}", "-f", str(n + 1), "-l", str(n + 1), "-x", "0", "-y", "0", "-W", str(round(w * scale)),
                                                         "-H", str(round(h * scale)), "-singlefile", str(pdf)], timeout=TIMEOUT) or None
        except (OSError, subprocess.SubprocessError):
            pass
    return result


def _epub_chapters(path, out):
    chapters = []
    with zipfile.ZipFile(path) as z:
        root = out / "epub"
        for member in z.namelist():
            target = (root / member).resolve()
            if member.endswith("/") or not str(target).startswith(str(root.resolve()) + os.sep):
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(z.read(member))
        try:
            container = z.read("META-INF/container.xml").decode("utf-8", "replace")
            opf = re.search(r'full-path="([^"]+)"', container)[1]
            package = z.read(opf).decode("utf-8", "replace")
        except (KeyError, TypeError):
            return []
    manifest = {}
    for tag in re.findall(r"<item\b[^>]*>", package):
        ident, href = re.search(r'\bid="([^"]*)"', tag), re.search(r'\bhref="([^"]*)"', tag)
        if ident and href:
            manifest[ident[1]] = href[1]
    for ref in re.findall(r'<itemref\b[^>]*\bidref="([^"]*)"', package)[:MAX_CHAPTERS]:
        href = manifest.get(ref)
        if not href:
            continue
        file = (root / posixpath.join(posixpath.dirname(opf), href.split("#")[0])).resolve()
        if str(file).startswith(str(root.resolve()) + os.sep) and file.is_file():
            chapters.append((decode(file.read_bytes()), file.parent))
    return chapters


def _mail_html(path, fmt, out):
    if fmt == "eml":
        import email
        from email import policy
        with open(path, "rb") as f:
            message = email.message_from_binary_file(f, policy=policy.default)
        body, refs = None, {}
        for part in message.walk():
            kind = part.get_content_type()
            if kind == "text/html" and body is None:
                body = decode(part.get_payload(decode=True) or b"", part.get_content_charset())
            elif part.get_content_maintype() == "image" and part.get("Content-ID"):
                refs[part["Content-ID"].strip("<>")] = part
        if body is None:
            return None
        for n, (cid, part) in enumerate(refs.items()):
            file = out / f"cid{n}.{part.get_content_subtype().split('+')[0]}"
            file.write_bytes(part.get_payload(decode=True) or b"")
            body = body.replace(f"cid:{cid}", file.resolve().as_uri())
        return body, out
    import olefile
    from ..formats.mail import _prop
    with olefile.OleFileIO(str(path)) as msg:
        raw = _prop(msg, "", "1013", ("0102",))
        if not raw:
            return None
    return decode(raw), out


def pdfs(path, fmt, out):
    out = Path(out)
    if fmt not in FORMATS:
        return []
    try:
        if fmt == "html":
            sources = [(decode(Path(path).read_bytes()), Path(path).parent)]
        elif fmt == "epub":
            sources = _epub_chapters(path, out)
        else:
            got = _mail_html(path, fmt, out)
            sources = [got] if got else []
    except Exception:  # noqa: BLE001
        return []
    made = (_print(_guard(markup, base), f"part{n}", out) for n, (markup, base) in enumerate(sources))
    return [p for p in made if p]
