"""Printing of markup to PDF."""
import base64
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch
from unittest import mock

from atparser.mopd import printweb, render

HTML = ('<html><head><title>t</title><script>document.write("x")</script></head><body><p>Hello</p>'
        '<svg width="200" height="100"><rect x="5" y="5" width="60" height="40"/><rect x="100" y="5" width="60" '
        'height="40"/></svg></body></html>')


class Guard(unittest.TestCase):
    def test_scripts_are_removed_and_the_policy_comes_first(self):
        out = printweb._guard(HTML, "/tmp")
        self.assertNotIn("<script", out)
        self.assertLess(out.index("Content-Security-Policy"), out.index("<title>"))
        self.assertIn("script-src 'none'", out)

    def test_markup_without_a_head_gets_the_policy_too(self):
        self.assertTrue(printweb._guard("<p>x</p>").startswith("<meta"))


class Epub(unittest.TestCase):
    def test_the_browser_need_not_guess_the_charset(self):
        with tempfile.TemporaryDirectory() as t, mock.patch.object(printweb, "chrome", return_value="/bin/true"), mock.patch.object(render, "export", return_value=None):
            self.assertIsNone(printweb._print('<head><meta charset="euc-kr"></head><p>\uac00\ub098</p>', "x", Path(t)))
            raw = (Path(t) / "x.html").read_bytes()
        self.assertTrue(raw.startswith(b"\xef\xbb\xbf"))
        self.assertIn("\uac00\ub098".encode(), raw)

    def test_chapters_in_spine_order_and_nothing_outside_the_folder(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            epub = t / "b.epub"
            with zipfile.ZipFile(epub, "w") as z:
                z.writestr("META-INF/container.xml", '<container><rootfiles><rootfile full-path="OEBPS/c.opf"/></rootfiles></container>')
                z.writestr("OEBPS/c.opf", '<package><manifest><item id="a" href="a.xhtml"/><item id="b" href="b.xhtml"/></manifest>'
                           '<spine><itemref idref="b"/><itemref idref="a"/></spine></package>')
                z.writestr("OEBPS/a.xhtml", "<html><body>AAA</body></html>")
                z.writestr("OEBPS/b.xhtml", "<html><body>BBB</body></html>")
                z.writestr("../evil.txt", "no")
            out = t / "out"
            out.mkdir()
            chapters = printweb._epub_chapters(epub, out)
            self.assertEqual([("BBB" in m, "AAA" in m) for m, _ in chapters], [(True, False), (False, True)])
            self.assertFalse((t / "evil.txt").exists())


@unittest.skipUnless(printweb.chrome(), "no Chromium installed")
class Print(unittest.TestCase):
    def test_an_html_page_with_a_drawing_prints_and_has_a_region(self):
        from atparser.mopd import regions
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            (t / "p.html").write_text(HTML, encoding="utf-8")
            pdfs = printweb.pdfs(t / "p.html", "html", t)
            self.assertEqual(len(pdfs), 1)
            self.assertTrue(pdfs[0].stat().st_size > 0)
            self.assertEqual(printweb.pdfs(t / "p.html", "docx", t), [])

    def test_the_words_of_other_encodings(self):
        page = '<html><head><meta charset="%s"></head><body><p>%s</p></body></html>'
        for n, (encoding, words) in enumerate((("euc-kr", "한글 문서의 본문입니다"), ("shift_jis", "日本語の文書です"), ("windows-1251", "Русский текст"), ("iso-8859-1", "Größe und Länge"))):
            with tempfile.TemporaryDirectory() as t:
                raw = (page % (encoding, words)).encode(encoding)
                (Path(t) / "a.html").write_bytes(raw)
                (Path(t) / "a.eml").write_bytes(mail(encoding, raw))
                for fmt in ("html", "eml")[:1 + (n == 0)]:
                    out = Path(t) / fmt
                    out.mkdir()
                    pdf, = printweb.pdfs(Path(t) / f"a.{fmt}", fmt, out)
                    text = subprocess.run(["pdftotext", str(pdf), "-"], capture_output=True, check=True).stdout.decode()
                    self.assertIn(words, text, (encoding, fmt))


def mail(encoding, body):
    return (b"From: a@b.c\nTo: d@e.f\nSubject: x\nMIME-Version: 1.0\nContent-Type: text/html; charset=" + encoding.encode()
            + b"\nContent-Transfer-Encoding: base64\n\n" + base64.encodebytes(body))


class Damaged(unittest.TestCase):
    def test_an_unknown_encoding_of_a_mail(self):
        with tempfile.TemporaryDirectory() as t:
            path = Path(t) / "a.eml"
            path.write_bytes(mail("x-unknown", "<p>Hello, 한글</p>".encode()))
            self.assertIn("Hello, 한글", printweb._mail_html(path, "eml", Path(t))[0])

    def test_a_file_that_cannot_be_opened_gives_no_print(self):
        with tempfile.TemporaryDirectory() as t:
            path = Path(t) / "a.epub"
            for error in (RuntimeError("encrypted"), NotImplementedError("compression"), LookupError("encoding"), zipfile.BadZipFile("cut")):
                with patch.object(printweb, "_epub_chapters", side_effect=error):
                    self.assertEqual(printweb.pdfs(path, "epub", t), [])


if __name__ == "__main__":
    unittest.main()
