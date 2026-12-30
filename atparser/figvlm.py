"""Reads embedded figure assets from disk."""
import base64
from contextvars import ContextVar
import io
import os
import re
import zipfile

TARGET_SIDE = 256
MAX_DPI = 1200
PDF_NATIVE_JPEG = os.environ.get("ATPARSER_FIGVLM_PDF_JPEG", "0") == "1"
MAX_DPI_NATIVE = 1200
TARGET_LONG = 1400
MAX_BYTES = 200 * 1024 * 1024
_FIG = re.compile(r"<figure\b([^<>]*)>(.*?)</figure>", re.S | re.I)
_PAGE = re.compile(r"^<!--\s*page\s+(\d+)\s*-->\s*$", re.M)
_ATTR = lambda n: re.compile(r'\b%s="([^"]*)"' % n)  # noqa: E731
_A_KIND, _A_SRC, _A_BBOX = _ATTR("data-kind"), _ATTR("data-src"), _ATTR("data-bbox")
_FENCE = re.compile(r"^[ \t]{0,3}(`{3,}|~{3,})[^\n]*\n.*?^[ \t]{0,3}\1[ \t]*$", re.S | re.M)


media = ContextVar("atparser_office_media", default=None)
LINE = 16


def note_legacy_path(fmt, kind, n, path):
    if media.get() is not None:
        media.get()[f"{fmt}:{kind}/{n}"] = path


def harvest_legacy_zip(ooxml_path):
    if media.get() is None:
        return
    try:
        with zipfile.ZipFile(ooxml_path) as z:
            tot = 0
            for i in z.infolist():
                if "/media/" in i.filename and i.file_size <= MAX_BYTES and tot + i.file_size <= 200 * 1024 * 1024:
                    media.get()[i.filename] = z.read(i)
                    tot += i.file_size
    except Exception:  # noqa: BLE001
        pass


class _Resolver:
    def __init__(self, path, fmt):
        self.path, self.fmt = path, (fmt or "").lower()
        self._zip = None
        self._names = None
        self._ole = None
        self._pdf = None
        self._eml = None
        self._rtf = None
        self._pageimg = {}
        self._pagesize = {}

    def _z(self):
        if self._zip is None:
            try:
                self._zip = zipfile.ZipFile(self.path)
                self._names = {n.lower(): n for n in self._zip.namelist()}
            except Exception:  # noqa: BLE001
                self._zip = False
        return self._zip

    def _zip_member(self, src):
        z = self._z()
        if not z:
            return None
        s = re.sub(r"^(?:\./|/)+", "", src.split("#")[0].split("?")[0])
        try:
            from urllib.parse import unquote
            s = unquote(s)
        except Exception:  # noqa: BLE001
            pass
        cands = [s, s.lower()]
        for c in cands:
            n = c if c in z.namelist() else self._names.get(c.lower())
            if n:
                return z.read(n) if z.getinfo(n).file_size <= MAX_BYTES else None
        base = os.path.basename(s).lower()
        hit = [n for n in self._names.values() if n.lower().endswith("/" + s.lower().lstrip("./"))]
        if not hit and base:
            hit = [n for n in self._names.values() if os.path.basename(n).lower() == base]
        if len(hit) >= 1:
            n = hit[0]
            return z.read(n) if z.getinfo(n).file_size <= MAX_BYTES else None
        return None

    def _hwp_stream(self, src):
        try:
            import olefile
            if self._ole is None:
                self._ole = olefile.OleFileIO(self.path)
            ole = self._ole
            want = src.replace("\\", "/").lower()
            for e in ole.listdir():
                if "/".join(e).lower() == want:
                    raw = ole.openstream(e).read()
                    try:
                        import zlib
                        return zlib.decompress(raw, -15)
                    except Exception:  # noqa: BLE001
                        return raw
        except Exception:  # noqa: BLE001
            pass
        return None

    def _file_ref(self, src):
        from urllib.parse import unquote, urlparse
        if src.startswith("data:"):
            m = re.match(r"data:[^;,]*(;base64)?,(.*)$", src, re.S)
            if m:
                return base64.b64decode(m.group(2)) if m.group(1) else unquote(m.group(2)).encode("latin-1", "ignore")
            return None
        u = urlparse(src)
        if u.scheme in ("http", "https", "ftp", "cid"):
            return None
        p = unquote(u.path if u.scheme == "file" else src.split("#")[0].split("?")[0])
        full = p if os.path.isabs(p) else os.path.join(os.path.dirname(os.path.abspath(self.path)), p)
        if os.path.isfile(full) and os.path.getsize(full) <= MAX_BYTES:
            with open(full, "rb") as f:
                return f.read()
        return None

    def _mail(self, src):
        import email
        from email import policy
        if self._eml is None:
            try:
                with open(self.path, "rb") as f:
                    self._eml = email.message_from_binary_file(f, policy=policy.default)
            except Exception:  # noqa: BLE001
                self._eml = False
        if not self._eml:
            return None
        key = src[4:] if src.startswith(("cid:", "att:")) else src
        for part in self._eml.walk():
            if part.get_content_maintype() != "image":
                continue
            cid = (part.get("Content-ID") or "").strip("<> ")
            if (src.startswith("cid:") and cid == key.strip("<>")) or (src.startswith("att:") and part.get_filename() == key):
                return part.get_payload(decode=True)
        return None

    def _rtf_pict(self, n):
        if self._rtf is None:
            self._rtf = _rtf_picts(self.path)
        return self._rtf[n - 1] if 0 < n <= len(self._rtf) else None

    def _pdf_images(self, page):
        if self._pdf is None:
            try:
                import pdfplumber
                self._pdf = pdfplumber.open(self.path)
            except Exception:  # noqa: BLE001
                self._pdf = False
        if not self._pdf or not (0 < page <= len(self._pdf.pages)):
            return []
        try:
            pg = self._pdf.pages[page - 1]
            W, H = float(pg.width), float(pg.height)
            out = []
            for im in pg.images:
                b = (max(0.0, im["x0"] / W), max(0.0, im["top"] / H), min(1.0, im["x1"] / W), min(1.0, im["bottom"] / H))
                if b[2] - b[0] > 0 and b[3] - b[1] > 0:
                    out.append((b, im, W, H))
            return out
        except Exception:  # noqa: BLE001
            return []

    def _pdf_native(self, page, bbox):
        def ar(b):
            return max(0.0, b[2] - b[0]) * max(0.0, b[3] - b[1])
        def inter(a, b):
            return ar((max(a[0], b[0]), max(a[1], b[1]), min(a[2], b[2]), min(a[3], b[3])))
        imgs = self._pdf_images(page)
        if not imgs:
            return None, 0
        fa = ar(bbox)
        inside = [(b, im, W, H) for b, im, W, H in imgs if inter(b, bbox) >= 0.5 * ar(b)]
        dpi = 0
        for b, im, W, H in inside:
            sw, sh = im.get("srcsize") or (0, 0)
            wpt, hpt = (b[2] - b[0]) * W, (b[3] - b[1]) * H
            if sw and sh and wpt > 0 and hpt > 0:
                dpi = max(dpi, int(72.0 * min(sw / wpt, sh / hpt)))
        if len(inside) == 1 and fa > 0:
            b, im, W, H = inside[0]
            if inter(b, bbox) >= 0.9 * fa and ar(b) <= 1.1 * fa:
                try:
                    from pdfminer.pdftypes import LITERALS_DCT_DECODE, resolve1
                    from pdfminer.psparser import LIT
                    st = im["stream"]
                    flt = resolve1(st.get("Filter"))
                    flt = flt if isinstance(flt, list) else [flt]
                    plain = (len(flt) == 1 and resolve1(flt[0]) in LITERALS_DCT_DECODE and st.decipher is None
                             and not any(k in st.attrs for k in ("Decode", "D", "DecodeParms", "DP", "Mask", "SMask",
                                                                  "ImageMask", "IM", "Alternates", "F"))
                             and resolve1(st.get("ColorSpace")) in (LIT("DeviceRGB"), LIT("DeviceGray"))
                             and resolve1(st.get("BitsPerComponent")) == 8)
                    if plain:
                        raw = st.get_rawdata()
                        if raw and raw[:2] == b"\xff\xd8":
                            return bytes(raw), dpi
                except Exception:  # noqa: BLE001
                    pass
        return None, dpi

    def _pdf_crop(self, page, bbox):
        try:
            left, t, r, b = bbox
            base = 144
            dpi = base
            if page not in self._pagesize:
                self._pagesize[page] = None
            raw, ndpi = self._pdf_native(page, bbox)
            if raw and PDF_NATIVE_JPEG:
                return raw
            im0 = self._pageimg.get((page, base))
            if im0 is None:
                im0 = self._render(page, base)
                self._pageimg[(page, base)] = im0
            if im0 is None:
                return None
            W0, H0 = im0.size
            px = min((r - left) * W0, (b - t) * H0)
            lng = max((r - left) * W0, (b - t) * H0)
            need = max(TARGET_SIDE / max(px, 1.0), TARGET_LONG / max(lng, 1.0))
            if need > 1.0:
                dpi = int(min(MAX_DPI, base * need))
            if ndpi > dpi:
                dpi = int(min(MAX_DPI_NATIVE, ndpi))
            if dpi > base:
                sc = dpi / float(base)
                c = self._render_clip(page, dpi, (int(left * W0 * sc), int(t * H0 * sc), int((r - left) * W0 * sc) + 1, int((b - t) * H0 * sc) + 1))
                if c is not None:
                    buf = io.BytesIO()
                    c.save(buf, "PNG")
                    return buf.getvalue()
            im = im0
            W, H = im.size
            c = im.crop((max(0, int(left * W)), max(0, int(t * H)), min(W, int(r * W) + 1), min(H, int(b * H) + 1)))
            buf = io.BytesIO()
            c.save(buf, "PNG")
            return buf.getvalue()
        except Exception:  # noqa: BLE001
            return None

    def _render_clip(self, page, dpi, box):
        import subprocess
        import tempfile
        from PIL import Image
        try:
            x, y, w, h = box
            with tempfile.TemporaryDirectory(prefix="figvlm_") as d:
                subprocess.run(["pdftoppm", "-f", str(page), "-l", str(page), "-r", str(dpi), "-x", str(max(0, x)), "-y", str(max(0, y)),
                                "-W", str(max(1, w)), "-H", str(max(1, h)), "-png", self.path, d + "/p"],
                               capture_output=True, timeout=120, check=True)
                fs = sorted(x for x in os.listdir(d) if x.endswith(".png"))
                return Image.open(os.path.join(d, fs[0])).convert("RGB") if fs else None
        except Exception:  # noqa: BLE001
            return None

    def _render(self, page, dpi):
        import subprocess
        import tempfile
        from PIL import Image
        with tempfile.TemporaryDirectory(prefix="figvlm_") as d:
            subprocess.run(["pdftoppm", "-f", str(page), "-l", str(page), "-r", str(dpi), "-png", self.path, d + "/p"],
                           capture_output=True, timeout=120, check=True)
            fs = sorted(x for x in os.listdir(d) if x.endswith(".png"))
            return Image.open(os.path.join(d, fs[0])).convert("RGB") if fs else None

    def bytes_for(self, attrs, page):
        src = (_A_SRC.search(attrs) or [None, None])[1] if _A_SRC.search(attrs) else None
        bb = _A_BBOX.search(attrs)
        if src:
            src = src.replace("&amp;", "&").replace("&quot;", '"')
        f = self.fmt
        if src is None and bb and f == "pdf":
            try:
                box = [float(x) for x in bb.group(1).split(",")]
                return self._pdf_crop(page, box) if len(box) == 4 else None
            except Exception:  # noqa: BLE001
                return None
        if not src:
            return None
        if src.startswith("data:"):
            return self._file_ref(src)
        m = re.match(r"^([a-z0-9]+):([a-z]+)/(\d+)$", src)
        if m and m.group(1) not in ("cid", "att", "http", "https", "file", "data"):
            fm, n = m.group(1), int(m.group(3))
            if fm == "rtf":
                return self._rtf_pict(n)
            return None
        if f in ("eml", "msg") and (src.startswith(("cid:", "att:"))):
            return self._mail(src) if f == "eml" else None
        if f == "hwp" or src.startswith("BinData/") and f == "hwp":
            return self._hwp_stream(src)
        if f in ("docx", "pptx", "xlsx", "odt", "odp", "ods", "hwpx", "epub", "docm", "pptm", "xlsm"):
            return self._zip_member(src)
        if f in ("html", "htm", "xhtml", "md"):
            return self._file_ref(src)
        z = self._zip_member(src) if zipfile.is_zipfile(self.path) else None
        return z if z else self._file_ref(src)


def _rtf_picts(path):
    try:
        with open(path, "rb") as f:
            s = f.read().decode("latin-1")
    except Exception:  # noqa: BLE001
        return []
    out, stack, i, n = [], [], 0, len(s)
    skip_words = ("\\nonshppict", "\\fonttbl", "\\stylesheet", "\\listtable", "\\listoverridetable")
    while i < n:
        c = s[i]
        if c == "{":
            j = i + 1
            m = re.match(r"\\\*?\\?[a-z]+", s[j:j + 40])
            word = m.group(0).replace("\\*", "") if m else ""
            if word and not word.startswith("\\"):
                word = "\\" + word
            stack.append(word)
            if word == "\\pict" and not any(w in skip_words for w in stack[:-1]):
                parts = []
                k, start, d = i + 1, i + 1, 1
                while k < n and d:
                    if s[k] == "\\" and k + 1 < n and s[k + 1] in "\\{}":
                        k += 2
                        continue
                    if s[k] == "{":
                        if d == 1:
                            parts.append(s[start:k])
                        d += 1
                    elif s[k] == "}":
                        if d == 1:
                            parts.append(s[start:k])
                        d -= 1
                        start = k + 1
                    k += 1
                grp = " ".join(parts)
                body = re.sub(r"\\[a-z]+-?\d* ?", "", grp) if "\\bin" not in grp else None
                hexs = re.sub(r"[^0-9a-fA-F]", "", body or "") if body is not None else ""
                data = None
                if re.search(r"\\(?:pngblip|jpegblip|emfblip|wmetafile)", grp) and len(hexs) % 2 == 0 and hexs:
                    try:
                        data = bytes.fromhex(hexs)
                    except ValueError:
                        data = None
                    if data and not re.search(r"\\(?:pngblip|jpegblip)", grp):
                        from .mopd import metafile
                        data = data if metafile.kind(data) else None
                out.append(data)
            i += 1
            continue
        if c == "}":
            if stack:
                stack.pop()
        elif c == "\\" and i + 1 < n and s[i + 1] in "\\{}":
            i += 1
        i += 1
    return out


def _plan(text, fmt_is_pdf):
    pages = [(m.start(), int(m.group(1))) for m in _PAGE.finditer(text)]
    fences = [(m.start(), m.end()) for m in _FENCE.finditer(text)]
    out = []
    for m in _FIG.finditer(text):
        if any(a <= m.start() < b for a, b in fences):
            continue
        pg = 1
        for pos, n in pages:
            if pos <= m.start():
                pg = n
        out.append((m.span(), m.group(1), m.group(2), pg))
    return out


def figvlm_on():
    return os.environ.get("ATPARSER_FIGVLM", "").strip().lower() not in ("", "off", "0", "none", "false")


small = ContextVar("atparser_small_pictures", default=None)


def mark_small():
    if small.get() is None:
        return False
    small.get()["left out"] += 1
    return small.get()["mark"]
