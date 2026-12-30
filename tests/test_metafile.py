"""Rendering of metafile pictures."""
import functools
import gzip
import io
import operator
import struct
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

from PIL import Image

from atparser.figvlm import _rtf_picts
from atparser.mopd import metafile, render


def wmf(colour=0x000080, wide=2000):
    record = lambda function, *words: struct.pack("<IH", 3 + len(words), function) + struct.pack(f"<{len(words)}H", *words)  # noqa: E731
    body = (record(0x020B, 0, 0) + record(0x020C, 1000, wide) + record(0x02FC, 0, colour & 0xFFFF, colour >> 16, 0) + record(0x012D, 0)
            + record(0x041B, 900, wide - 100, 100, 100) + record(0))
    head = struct.pack("<IHHHHHHI", 0x9AC6CDD7, 0, 0, 0, wide, 1000, 1000, 0)
    head += struct.pack("<H", functools.reduce(operator.xor, struct.unpack("<10H", head)))
    return head + struct.pack("<HHHIHIH", 1, 9, 0x0300, (18 + len(body)) // 2, 1, 7, 0) + body


def docx(path, **media):
    with zipfile.ZipFile(path, "w") as z:
        for name, data in media.items():
            z.writestr(f"word/media/{name}.wmf", data)


TAG = '<figure data-kind="image" data-src="word/media/%s.wmf"></figure>'


class Metafiles(unittest.TestCase):
    def test_what_is_one(self):
        self.assertEqual(metafile.kind(wmf()), ("wmf", wmf()))
        self.assertEqual(metafile.kind(gzip.compress(wmf())), ("wmf", wmf()))
        self.assertEqual(metafile.kind(b"\x01\0\0\0" + bytes(36) + b" EMF" + bytes(40))[0], "emf")
        for raw in (None, b"", b"\x89PNG\r\n\x1a\n", b"\x01\0\0\0" + bytes(80), b"\x1f\x8bno"):
            self.assertIsNone(metafile.kind(raw))

    def test_all_of_a_document_are_drawn_at_once(self):
        calls = []
        with tempfile.TemporaryDirectory() as t, mock.patch.object(metafile, "draw", lambda files: calls.append(len(files)) or [b"drawn %d" % n for n in range(len(files))]):
            path = Path(t) / "a.docx"
            docx(path, one=wmf(), two=wmf(0x8000), again=wmf())
            resolver = render.Resolver(path, "docx", [TAG % "one" + TAG % "two", TAG % "again"])
            self.assertEqual([resolver(TAG % n, 1) for n in ("two", "one", "again", "two")], [b"drawn 0", b"drawn 1", b"drawn 1", b"drawn 0"])
            self.assertEqual(calls, [2])
            resolver.close()

    def test_one_that_cannot_be_drawn_stays_as_it_is(self):
        with tempfile.TemporaryDirectory() as t, mock.patch.object(render, "soffice", lambda: None):
            path = Path(t) / "a.docx"
            docx(path, one=wmf())
            resolver = render.Resolver(path, "docx", [TAG % "one"])
            self.assertEqual(resolver(TAG % "one", 1), wmf())
            resolver.close()

    def test_a_metafile_of_an_rtf(self):
        with tempfile.TemporaryDirectory() as t:
            path = Path(t) / "a.rtf"
            path.write_text(r"{\rtf1{\pict\wmetafile8\picw10 " + wmf().hex() + r"}{\pict\emfblip 00}}", encoding="ascii")
            self.assertEqual(_rtf_picts(path), [wmf(), None])

    @unittest.skipUnless(render.soffice(), "no LibreOffice")
    def test_the_print_is_cut_to_the_picture(self):
        wide, square = (Image.open(io.BytesIO(p)) for p in metafile.draw([("wmf", wmf()), ("wmf", wmf(0x8000, 1000))]))
        self.assertGreater(wide.width, 1.6 * wide.height)
        self.assertLess(abs(square.width - square.height), .15 * square.height)
        red, green, blue = wide.getpixel((wide.width // 2, wide.height // 2))
        self.assertTrue(red > 100 > max(green, blue))


if __name__ == "__main__":
    unittest.main()
