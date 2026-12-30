"""Pictures of web pages, books and mail."""
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from PIL import Image

import mailfix
from atparser.convert import convert
from atparser.mopd import core
from test_pipeline import Stub

SEEN = '<figure data-type="natural_image">\n<picture_description>A chair by a window</picture_description>\n</figure>'
TEXT = "The meeting starts at nine in the large hall."


class PagesDrawnByUs(unittest.TestCase):
    def merged(self, name, data, reading, page_only=True):
        with tempfile.TemporaryDirectory() as tmp, patch.object(core, "_BODY_POLICY", "novel"), \
                patch.dict(os.environ, ATPARSER_PAGE_FALLBACK="all"):
            root = Path(tmp)
            Image.new("RGB", (300, 200), "white").save(root / "a.png")
            (root / name).write_bytes(data)
            convert(str(root / name), str(root / "out"), page_md=str(root / "p.md"), mode="page_hybrid", model=Stub(reading), log=None)
            return (root / "p.md").read_text(encoding="utf-8")

    def documents(self):
        html = f"<html><body><h1>Notice</h1><p>{TEXT}</p></body></html>".encode()
        yield "n.html", html
        yield "n.md", f"# Notice\n\n{TEXT}\n".encode()
        yield "n.eml", b"Subject: Notice\r\nFrom: a@example.org\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n" + TEXT.encode() + b"\r\n"
        yield "n.msg", mailfix.msg_bytes(subject="Notice", sender="Ann", body=TEXT)

    def test_a_picture_only_the_reading_has_is_invented(self):
        for name, data in self.documents():
            with self.subTest(name):
                out = self.merged(name, data, f"# Notice\n\n{TEXT}\n\n{SEEN}")
                self.assertIn(TEXT, out)
                self.assertNotIn("<figure", out)

    def test_the_old_behaviour_has_a_switch(self):
        name, data = next(d for d in self.documents() if d[0].endswith(".msg"))
        with patch.dict(os.environ, ATPARSER_FLOW_PICTURES="0"):
            self.assertIn("<figure", self.merged(name, data, f"# Notice\n\n{TEXT}\n\n{SEEN}"))

    def test_the_picture_of_the_document_stays_and_takes_the_words_beside_it(self):
        html = f'<html><body><h1>Notice</h1><p>{TEXT}</p><img src="a.png"><p>Signed for the committee.</p></body></html>'.encode()
        out = self.merged("n.html", html, f"# Notice\n\n{TEXT}\n\nHana Kim\n\nSigned for the committee.")
        self.assertEqual(out.count("<figure"), 1)
        self.assertNotIn("Hana", core._FIG.sub("", out))
        self.assertIn("Signed for the committee.", core._FIG.sub("", out))


if __name__ == "__main__":
    unittest.main()
