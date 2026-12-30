"""Stored picture forms."""
import gzip
import io
import os
import struct
import tempfile
import unittest
import zipfile
from pathlib import Path

from PIL import Image

from atparser.convert import convert
from atparser.formats.legacy import SOFFICE
from atparser.mopd import render
from test_second_look_flow import Views, figure, png


def convert_file(name, raw, model, mode="image"):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / name
        path.write_bytes(raw)
        _, _, stats = convert(str(path), t + "/out", mode=mode, model=model, log=None)
        return (Path(t) / "out" / (path.stem + ".md")).read_text(), stats["mopd_warnings"]


class Rtf(unittest.TestCase):
    def test_the_payload_may_follow_a_group_directly(self):
        raw = png((60, 40))
        for between in ("{\\*\\blipuid 00112233445566778899aabbccddeeff}", "{\\*\\blipuid 00112233445566778899aabbccddeeff}\n", " ", "\n"):
            text = "{\\rtf1\\ansi Before.\\par {\\*\\shppict{\\pict\\picw60\\pich40\\pngblip\\bliptag-500032471" + between + raw.hex() + "}}\\par After.}"
            out, warnings = convert_file("a.rtf", text.encode(), Views(figure("Main entrance"), "", ""))
            self.assertIn("Main entrance", out)
            self.assertEqual(warnings, [])


class Zip(unittest.TestCase):
    def test_a_damaged_member(self):
        noise = io.BytesIO()
        Image.effect_noise((120, 90), 60).save(noise, "BMP")
        whole = io.BytesIO()
        with zipfile.ZipFile(whole, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("word/media/image1.bmp", noise.getvalue())
        whole, tag = whole.getvalue(), '<figure data-kind="image" data-src="word/media/image1.bmp">'
        start, end, centre = whole.index(b"image1.bmp") + 10, whole.index(b"PK\1\2"), whole.index(b"PK\1\2")
        with tempfile.TemporaryDirectory() as t:
            path = Path(t) / "a.docx"

            def read(raw):
                path.write_bytes(raw)
                resolver = render.Resolver(path, "docx")
                try:
                    return resolver(tag, 1)
                finally:
                    resolver.close()
            self.assertEqual(read(whole), noise.getvalue())
            for at in range(start, end, 97):
                self.assertIsNone(read(whole[:at] + bytes([whole[at] ^ 255]) + whole[at + 1:]))
            for place, value in ((8, 99), (8, 14), (6, 1)):
                raw = bytearray(whole)
                raw[place] = raw[centre + place + 2] = value
                self.assertIsNone(read(bytes(raw)))


def wmf(text):
    record = lambda function, *values, tail=b"": struct.pack("<IH%dh" % len(values), 3 + len(values) + len(tail) // 2, function, *values) + tail
    raw = text.encode() + b"\0" * (len(text) % 2)
    font = struct.pack("<5h8B", -300, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 0) + b"Arial\0"
    records = [record(0x20B, 0, 0), record(0x20C, 1440, 5760), record(0x41B, 1400, 5700, 40, 40), record(0x2FB, tail=font), record(0x12D, 0),
               record(0x521, len(text), tail=raw + struct.pack("<2h", 500, 400)), record(0)]
    body = b"".join(records)
    head = struct.pack("<HHHIHIH", 1, 9, 0x300, 9 + len(body) // 2, 1, max(map(len, records)) // 2, 0)
    place = struct.pack("<IH4hHI", 0x9AC6CDD7, 0, 0, 0, 5760, 1440, 1440, 0)
    check = 0
    for word in struct.unpack("<10H", place):
        check ^= word
    return place + struct.pack("<H", check) + head + body


@unittest.skipUnless(os.path.isfile(SOFFICE), "no LibreOffice")
class Vector(unittest.TestCase):
    def read(self, name, raw):
        got = []

        def look(im):
            got.append(im)
            return figure("Main entrance")
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / name).write_bytes(raw)
            (Path(t) / "a.md").write_text(f"Before.\n\n![]({name})\n\nAfter.\n")
            convert(t + "/a.md", t + "/out", mode="image", model=Views(look, look, look), log=None)
            self.assertIn("Main entrance", (Path(t) / "out/a.md").read_text())
        self.assertEqual(len(got), 1)
        return got[0]

    def test_metafiles(self):
        for name, raw in (("a.wmf", wmf("Main entrance")), ("a.wmz", gzip.compress(wmf("Main entrance")))):
            im = self.read(name, raw)
            self.assertAlmostEqual(im.width / im.height, 4.15, delta=.4)
            self.assertGreater(im.width, 700)
            self.assertLess(im.convert("L").getextrema()[0], 60)

    def test_svg(self):
        im = self.read("a.svg", b"<?xml version='1.0'?><svg xmlns='http://www.w3.org/2000/svg' width='400' height='100'><rect x='2' y='2' width='396' height='96' "
                       b"fill='none' stroke='black'/><text x='30' y='60' font-size='30'>Main entrance</text></svg>")
        self.assertAlmostEqual(im.width / im.height, 4.1, delta=.4)

    def test_an_empty_drawing_is_no_picture(self):
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / "a.svg").write_bytes(b"<svg xmlns='http://www.w3.org/2000/svg' width='400' height='100'></svg>")
            (Path(t) / "a.md").write_text("Before.\n\n![](a.svg)\n\nAfter.\n")
            convert(t + "/a.md", t + "/out", mode="image", model=Views("", "", ""), log=None)
            self.assertIn("After.", (Path(t) / "out/a.md").read_text())


class Large(unittest.TestCase):
    def test_a_scan_without_compression(self):
        with tempfile.TemporaryDirectory() as t:
            Image.new("RGB", (2480, 3300), "white").save(Path(t) / "scan.bmp")
            (Path(t) / "a.html").write_text("<p>Start</p><p><img src='scan.bmp'></p>")
            convert(t + "/a.html", t + "/out", mode="image", model=Views(figure("Main entrance"), "", ""), log=None)
            self.assertIn("Main entrance", (Path(t) / "out/a.md").read_text())


if __name__ == "__main__":
    unittest.main()
