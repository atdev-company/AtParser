"""Reads damaged zip packages as far as possible."""
import contextvars
import io
import os
import struct
import zipfile
import zlib

_events = contextvars.ContextVar("atparser_zipsalv_events", default=None)


def begin():
    return _events.set([])


def end(token):
    _events.reset(token)


def events():
    return _events.get()


def _inflate(raw, method):
    if method == 0:
        return bytes(raw)
    if method != 8:
        return b""
    d = zlib.decompressobj(-15)
    out = []
    try:
        for i in range(0, len(raw), 4096):
            out.append(d.decompress(raw[i:i + 4096]))
            if d.eof:
                break
    except zlib.error:
        pass
    return b"".join(out)


def _name_ok(n):
    return bool(n) and len(n) < 512 and all(ord(c) >= 32 and c != "\x7f" for c in n)


def _scan(data):
    heads = []
    i = 0
    while True:
        i = data.find(b"PK\x03\x04", i)
        if i < 0 or i + 30 > len(data):
            break
        _s, _v, flag, method, _t, _d, _crc, cs, _us, nl, el = struct.unpack("<4sHHHHHIIIHH", data[i:i + 30])
        try:
            name = data[i + 30:i + 30 + nl].decode("utf-8" if flag & 0x800 else "cp437")
        except UnicodeDecodeError:
            i += 4
            continue
        ds = i + 30 + nl + el
        if not _name_ok(name) or ds > len(data) or method not in (0, 8):
            i += 4
            continue
        heads.append((name, method, flag, cs, ds, i))
        i = ds
    return heads


def rebuild(data):
    heads = _scan(data)
    if not heads:
        return None
    out = io.BytesIO()
    seen = set()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as zw:
        for k, (name, method, flag, cs, ds, hs) in enumerate(heads):
            if name.endswith("/") or name in seen:
                continue
            end_ = heads[k + 1][5] if k + 1 < len(heads) else len(data)
            if cs and not flag & 8:
                end_ = min(end_, ds + cs)
            seen.add(name)
            zw.writestr(name, _inflate(data[ds:end_], method))
    return out.getvalue()


class SalvagingZip(zipfile.ZipFile):
    def __init__(self, file, events, mode="r", *a, **k):
        self._events = events
        try:
            super().__init__(file, mode, *a, **k)
        except (zipfile.BadZipFile, UnicodeDecodeError, struct.error, EOFError):
            if mode != "r" or not isinstance(file, (str, os.PathLike)):
                raise
            with open(file, "rb") as f:
                fixed = rebuild(f.read())
            if fixed is None:
                raise
            super().__init__(io.BytesIO(fixed), "r")
            events.append((str(file), "open"))

    def read(self, name, pwd=None):
        try:
            return super().read(name, pwd)
        except (zlib.error, zipfile.BadZipFile, EOFError):
            self._events.append((self.filename, name))
            zi = self.getinfo(name) if not isinstance(name, zipfile.ZipInfo) else name
            fp = self.fp
            fp.seek(zi.header_offset)
            h = fp.read(30)
            nl, el = struct.unpack("<HH", h[26:30])
            fp.seek(zi.header_offset + 30 + nl + el)
            return _inflate(fp.read(zi.compress_size), zi.compress_type)


class MemZip(SalvagingZip):
    def __init__(self, data, filename, events, share):
        self._share = share
        self._events = events
        if data is None:
            zipfile.ZipFile.__init__(self, filename, "r")
        else:
            zipfile.ZipFile.__init__(self, io.BytesIO(data), "r")
            self.filename = filename
            if self._share.get("odd") is None:
                self._share["odd"] = any(not 0 <= zi.header_offset <= len(data) for zi in self.filelist)
            if self._share["odd"]:
                raise zipfile.BadZipFile("odd member offsets")

    def _RealGetContents(self):
        toc = self._share["toc"]
        if toc is None:
            super()._RealGetContents()
            self._share["toc"] = (list(self.filelist), dict(self.NameToInfo), self.start_dir, self._comment)
        else:
            fl, nm, sd, cm = toc
            self.filelist = list(fl)
            self.NameToInfo = dict(nm)
            self.start_dir = sd
            self._comment = cm

    def _fast(self, name):
        zi = self.NameToInfo.get(name)
        if zi is None or zi.flag_bits & 0x1 or name.endswith("/") or zi.is_dir():
            return None
        m = zi.compress_type
        if m != 8 and m != 0:
            return None
        data = self._share["data"]
        off = zi.header_offset
        if data is None:
            return self._fast_fp(zi, name, m)
        h = data[off:off + 30]
        if len(h) != 30 or h[:4] != b"PK\x03\x04":
            return None
        nl, el = struct.unpack("<HH", h[26:30])
        fn = data[off + 30:off + 30 + nl]
        try:
            fn = fn.decode("utf-8" if zi.flag_bits & 0x800 else "cp437")
        except UnicodeDecodeError:
            return None
        if fn != zi.orig_filename:
            return None
        a = off + 30 + nl + el
        raw = data[a:a + zi.compress_size]
        return self._finish(zi, m, raw)

    def _fast_fp(self, zi, name, m):
        with self._lock:
            fp = self.fp
            off = zi.header_offset
            fp.seek(off)
            h = fp.read(30)
            if len(h) != 30 or h[:4] != b"PK\x03\x04":
                return None
            nl, el = struct.unpack("<HH", h[26:30])
            fn = fp.read(nl)
            try:
                fn = fn.decode("utf-8" if zi.flag_bits & 0x800 else "cp437")
            except UnicodeDecodeError:
                return None
            if fn != zi.orig_filename:
                return None
            fp.seek(off + 30 + nl + el)
            raw = fp.read(zi.compress_size)
        return self._finish(zi, m, raw)

    @staticmethod
    def _finish(zi, m, raw):
        if len(raw) != zi.compress_size:
            return None
        if m == 8:
            d = zlib.decompressobj(-15)
            try:
                out = d.decompress(raw)
            except zlib.error:
                return None
            if not d.eof or d.unused_data:
                return None
        else:
            out = raw
        if len(out) != zi.file_size or zlib.crc32(out) != zi.CRC:
            return None
        return out

    def read(self, name, pwd=None):
        if pwd is None and type(name) is str:
            rd = self._share["rd"]
            b = rd.get(name)
            if b is not None:
                return b
            b = self._fast(name)
            if b is None:
                try:
                    b = zipfile.ZipFile.read(self, name)
                except (zlib.error, zipfile.BadZipFile, EOFError):
                    return SalvagingZip.read(self, name)
            sh = self._share
            if len(b) <= 8 * 1024 * 1024 and sh.get("rdn", 0) + len(b) <= 48 * 1024 * 1024:
                sh["rdn"] = sh.get("rdn", 0) + len(b)
                rd[name] = b
            return b
        return SalvagingZip.read(self, name, pwd)


_MAIN = ("xl/workbook.xml", "word/document.xml", "ppt/presentation.xml", "Contents/header.xml", "content.xml", "META-INF/container.xml")


def respell(z):
    info = z.NameToInfo
    if any(n in info for n in _MAIN) or not info or len(info) > 20000:
        return z
    keys = {n.replace("\\", "/").lower(): n for n in info}
    if len(keys) < len(info) or any(k.startswith("/") or ".." in k.split("/") or ":" in k.split("/")[0] for k in keys) or not any(m.lower() in keys for m in _MAIN):
        return z
    import copy
    import posixpath
    import re
    say = {m.lower(): m for m in _MAIN + ("[Content_Types].xml",)}
    for k, n in keys.items():
        if k == "[content_types].xml" or k.endswith(".rels"):
            try:
                t = z.read(n).decode("utf-8", "replace")
            except Exception:  # noqa: BLE001
                continue
            base = posixpath.dirname(posixpath.dirname(k))
            for x in re.findall(r"(?:PartName|Target)\s*=\s*[\"']([^\"'<>:?#]+)[\"']", t):
                x = x.replace("\\", "/")
                y = x.lstrip("/") if x.startswith("/") or k == "[content_types].xml" else posixpath.normpath(posixpath.join(base, x))
                if not y.startswith("..") and y.lower() in keys:
                    say.setdefault(y.lower(), y)
    for m in list(say.values()):
        r = posixpath.join(posixpath.dirname(m), "_rels", posixpath.basename(m) + ".rels")
        say.setdefault(r.lower(), r)
    new = {}
    for k, n in keys.items():
        zi = copy.copy(info[n])
        zi.filename = say.get(k, k)
        new[zi.filename] = zi
    z.NameToInfo, z.filelist = new, list(new.values())
    return z


def open_zip(path):
    ev = _events.get()
    if ev is None:
        return respell(zipfile.ZipFile(path))
    try:
        from . import fcache
        sh = fcache.zshare(path)
        if sh is not None:
            return respell(MemZip(sh["data"], os.fspath(path), ev, sh))
    except Exception:  # noqa: BLE001
        pass
    return respell(SalvagingZip(path, ev))
