"""Figures inside pictured forms."""
import io
import tempfile
import unittest
import zlib
from pathlib import Path

from PIL import Image, ImageDraw

from atparser.convert import convert
from test_second_look_flow import Views, figure, table

FORM = "\n\n".join([figure("ACME Harbour Ltd", kind="logo"), "# Application form", table(("Name", "Miller"), ("City", "Hamburg"), ("Order", "4711")),
                    "Please send the form back to us within ten days.", figure("J. Novak", kind="signature"), "Hamburg, 3 May"])
SEEN = "# Report\n\nFirst paragraph.\n\n" + figure("Never printed") + "\n\nLast paragraph."


def picture():
    im = Image.new("RGB", (600, 840), "white")
    for y in range(40, 800, 60):
        ImageDraw.Draw(im).text((40, y), "Some words of a form", fill="black", font_size=28)
    return im


def pdf(im, size=(300, 420)):
    page = "BT /F1 20 Tf 60 780 Td (Report) Tj /F1 11 Tf 0 -40 Td (First paragraph.) Tj 0 -480 Td (Last paragraph.) Tj ET q %d 0 0 %d 60 %d cm /I Do Q" % (*size, 710 - size[1])
    page = page.encode()
    data = zlib.compress(im.tobytes())
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
               b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Resources << /Font << /F1 3 0 R >> /XObject << /I 6 0 R >> >> >>",
               b"<< /Length %d >>\nstream\n%s\nendstream" % (len(page), page),
               b"<< /Type /XObject /Subtype /Image /Width %d /Height %d /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length %d >>\nstream\n%s\nendstream"
               % (*im.size, len(data), data)]
    out, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        at.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (i, o)
    return out + b"xref\n0 %d\n0000000000 65535 f \n" % (len(at) + 1) + b"".join(b"%010d 00000 n \n" % n for n in at) + (
        b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(at) + 1, len(out)))


class Inner(unittest.TestCase):
    def merged(self, name, raw, **files):
        page = lambda im: SEEN
        with tempfile.TemporaryDirectory() as t:
            for file, data in {name: raw, **files}.items():
                (Path(t) / file.replace("__", ".")).write_bytes(data)
            model = Views(FORM, FORM, page)
            read = model.read
            model.read = lambda images: [dict(raw=SEEN, finish="stop", ntok=1, violations=[]) if abs(im.width / im.height - 595 / 842) < .003 or im.width / im.height > .73 else r
                                         for im, r in zip(images, read(images))]
            convert(t + "/" + name, t + "/out", mode="page_hybrid", model=model, log=None)
            return (Path(t) / "out" / (Path(name).stem + ".md")).read_text()

    def check(self, out):
        for words in ("ACME Harbour Ltd", "Application form", "4711", "J. Novak", "Hamburg, 3 May", "First paragraph.", "Last paragraph."):
            self.assertIn(words, out)
        self.assertNotIn("Never printed", out)

    def test_pdf(self):
        self.check(self.merged("a.pdf", pdf(picture())))

    def test_web_page(self):
        raw = io.BytesIO()
        picture().save(raw, "PNG")
        self.check(self.merged("a.html", b"<h1>Report</h1><p>First paragraph.</p><p><img src='p.png'></p><p>Last paragraph.</p>", p__png=raw.getvalue()))


if __name__ == "__main__":
    unittest.main()
