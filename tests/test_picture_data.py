"""Inline picture data in source text."""
import base64
import io
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from PIL import Image

from atparser import mdapi, stdmark
from atparser.convert import convert


def uri(color):
    b = io.BytesIO()
    Image.effect_noise((90, 60), 80).convert("RGB").save(b, "PNG")
    return "data:image/png;base64," + base64.b64encode(b.getvalue()).decode()


HTML = "<html><body><h1>제목</h1><p>첫 문단입니다.</p><img src=\"{}\" alt=\"지도\"><p>가운데 문단입니다.</p><img src=\"pic/a.png\" alt=\"사진\"><p>끝 문단입니다.</p><img src=\"{}\"></body></html>"
MD = "# 제목\n\n첫 문단입니다.\n\n![지도]({})\n\n가운데 문단입니다.\n\n![사진](pic/a.png)\n\n끝 문단입니다.\n\n![도표]({})\n"


class PictureData(unittest.TestCase):
    def run_one(self, ext, body, **kw):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / f"x.{ext}"
            src.write_text(body.format(uri(1), uri(2)), encoding="utf-8")
            page = Path(d) / "page.md"
            _, pages, _ = convert(str(src), str(Path(d) / "out"), page_md=str(page), log=None, **kw)
            return ((Path(d) / "out/x.md").read_text(encoding="utf-8"), page.read_text(encoding="utf-8"), pages, (Path(d) / "out/x.json").read_text(encoding="utf-8"),
                    mdapi.to_markdown(str(src)))

    def test_html_and_markdown(self):
        for ext, body in (("html", HTML), ("md", MD)):
            md, page, pages, js, api = self.run_one(ext, body)
            for text in (md, page, api, "".join(m for _, m in pages)):
                self.assertNotIn("base64", text, ext)
                self.assertIn(f'data-src="{ext}:image/1">지도</figure>', text)
                self.assertIn('data-src="pic/a.png">사진</figure>', text)
                self.assertIn(f'data-src="{ext}:image/3"', text)
                self.assertIn("가운데 문단입니다.", text)
            self.assertEqual(api, md)

    def test_the_json_keeps_the_data(self):
        self.assertIn("base64", self.run_one("html", HTML)[3])

    def test_the_data_on_request(self):
        with mock.patch.dict(os.environ, ATPARSER_PICTURE_DATA="1"):
            md, page, _, _, api = self.run_one("html", HTML)
        self.assertTrue(all(t.count("base64") == 2 for t in (md, page, api)))

    def test_short_table_form_too(self):
        md = self.run_one("html", HTML, cfg={"table_format": "compact"})[0]
        self.assertNotIn("base64", md)
        self.assertIn("![지도](html:image/1)", md)

    def test_text_without_such_pictures(self):
        t = '<figure data-kind="image" data-src="a.png"></figure> data:image/png;base64,AAAA'
        self.assertIs(stdmark.short_sources(t, "html"), t)


if __name__ == "__main__":
    unittest.main()
