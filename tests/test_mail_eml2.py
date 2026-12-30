"""Further cases of mail reading."""
import gzip
import io
import os
import random
import sys
import tempfile
import unittest
import zlib
from email.message import EmailMessage
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from atparser.convert import _txt_head, convert  # noqa: E402


def conv(data, ext=".eml"):
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "x" + ext)
        with open(p, "wb") as f:
            f.write(data)
        convert(p, d, page_md=os.path.join(d, "p.md"), log=None)
        with open(os.path.join(d, "p.md"), encoding="utf-8") as f:
            return f.read()


def head(data):
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "x.bin")
        with open(p, "wb") as f:
            f.write(data)
        return _txt_head(p)


def off(name):
    return mock.patch.dict(os.environ, ATPARSER_HCONV="-" + name)


def mail(body, subtype="plain", charset="utf-8", cte=None):
    m = EmailMessage()
    m["Subject"], m["From"], m["To"] = "Report", "Ann <user1@example.com>", "Bob <user2@example.com>"
    m.set_content(body, subtype=subtype, charset=charset, **({"cte": cte} if cte else {}))
    return m.as_bytes()


def binaries():
    r = random.Random(7)
    noise = bytes(r.getrandbits(8) for _ in range(3000))
    esc = b"\x1b$B\x1b(B\x1b$)C"
    low = bytes(r.randrange(1, 32) for _ in range(600))
    seven = bytes(r.randrange(1, 128) for _ in range(3000))
    base = [noise, noise[:200], low, seven, low + b"words " * 40, b"\x89PNG\r\n\x1a\n" + noise, b"\x7fELF\x02\x01\x01" + bytes(40) + noise,
            gzip.compress(b"hello " * 500, mtime=0), zlib.compress(noise), b"GIF89a\x01\x00\x01\x00" + noise[:300],
            b"\xff\xd8\xff\xe0\x00\x10JFIF\x00" + noise, b"RIFF\x24\x00\x00\x00WAVEfmt " + noise]
    return base + [esc * 3 + x for x in (noise, low, seven, b"\x7fELF" + bytes(300))] + \
        [b"".join(esc + low[i:i + 30] for i in range(0, 600, 30)), esc + bytes(500), noise[:1000] + esc + noise[1000:], b"\x0e\x0f" * 400 + b"text"]


class Iso2022(unittest.TestCase):
    JA = "会議の資料を送ります。\nよろしくお願いします。\n" * 5

    def test_japanese_7bit_mail_is_read(self):
        data = mail(self.JA, charset="iso-2022-jp", cte="7bit").replace(b"Ann <", "山田 <".encode("cp932"))
        self.assertIn(b"\x1b$B", data)
        self.assertIn("会議の資料を送ります", conv(data))
        with off("iso2022"):
            with self.assertRaises(Exception):
                conv(data)

    def test_korean_shift_out_text(self):
        data = b"Subject: x\r\n\r\n\x1b$)C" + b"\x0eGQ1[\x0f ok " * 60
        self.assertIsNotNone(head(data))

    def test_shift_out_without_designation_counts(self):
        self.assertIsNone(head(b"\x0e\x0f ab " * 100))

    def test_binaries_stay_refused(self):
        bs = binaries()
        self.assertEqual(len(bs), 20)
        for k, b in enumerate(bs):
            self.assertIsNone(head(b), k)


BR = """<html><body><div>%s</div></body></html>"""


class BrLines(unittest.TestCase):
    def out(self, inner):
        return conv(mail(BR % inner, subtype="html"))

    def test_quoted_header_and_signature(self):
        o = self.out("-----Original Message-----<br>From: Ann &lt;user1@example.com&gt;<br>To: Bob<br>Subject: Room booking.")
        self.assertIn("-----Original Message-----\nFrom: Ann <user1@example.com>\nTo: Bob\nSubject: Room booking.", o)
        o = self.out("Thanks for coming.<br><font>Kim Lee<br>ACME Ltd<br>T 000-1111</font>")
        self.assertIn("Thanks for coming.\nKim Lee\nACME Ltd\nT 000-1111", o)
        with off("mailbr"):
            self.assertIn("Kim Lee ACME Ltd", self.out("Kim Lee<br>ACME Ltd<br>T 000-1111"))

    def test_sentence_is_not_torn(self):
        for a, b in (("Please find the report", "attached to this mail."), ("보내드린 자료를", "확인해 주세요."),
                     ("Our next meeting takes place on the first", "Monday of March in the large room upstairs."),
                     ("We moved the date of the", "Annual Meeting to May.")):
            self.assertIn(a + " " + b, self.out(a + "<br>" + b))

    def test_blank_line_still_ends_the_paragraph(self):
        self.assertIn("One line\n\nTwo line", self.out("One line<br><br>Two line"))


class QuoteParagraphs(unittest.TestCase):
    BODY = "Hello\n\n> Dear Ann,\n>\n> first part of it\n> goes on here\n>\n> - one\n> - two\n>\n> Kim\n"

    def test_empty_quoted_line_ends_paragraph(self):
        o = conv(mail(self.BODY))
        self.assertIn("> Dear Ann,\n>\n> first part of it goes on here\n", o)
        self.assertNotIn("two Kim", o)

    def test_wrapped_lines_stay_one(self):
        self.assertIn("> first line of a sentence and its end", conv(mail("> first line of a sentence\n> and its end\n")))

    def test_other_quote_depth_ends_paragraph(self):
        self.assertIn("> Ann wrote:\n>\n> Dear Bob,", conv(mail("> Ann wrote:\n>> Dear Bob,\n")))

    def test_switch(self):
        with off("mailquotepara"):
            self.assertIn("two Kim", conv(mail(self.BODY)))

TITLE = """<div style="font-size:10pt"><p>Dear all, here is what happens this week in the building.</p>
<p><span style="font-size:13pt">%s</span></p><p>%s</p>
<p><b>Bring your badge</b></p><p>The doors stay locked after six in the evening.</p>
<p><span style="font-size:13pt">Kim Lee, ACME Ltd</span></p></div>"""


class Titles(unittest.TestCase):
    BODY = TITLE % ("Affected rooms", "The large room and the two small rooms upstairs stay closed.")

    def out(self, html, on=True):
        with mock.patch.dict(os.environ, ATPARSER_HCONV="+mailhead" if on else ""):
            return conv(mail(html, subtype="html"))

    def test_larger_line_with_text_below_is_a_heading(self):
        o = self.out(self.BODY)
        self.assertIn("## Affected rooms", o)
        self.assertNotIn("# Bring your badge", o)
        self.assertNotIn("# Kim Lee", o)

    def test_off_by_default(self):
        self.assertNotIn("## Affected", self.out(self.BODY, on=False))

    def test_sentence_price_and_own_headings(self):
        self.assertNotIn("## ", self.out(TITLE % ("We are closed today.", "Please come back on Monday morning.")))
        self.assertNotIn("## ", self.out(TITLE % ("Only $25 this week", "The offer ends on Friday at noon sharp.")))
        self.assertNotIn("## Affected", self.out("<h2>Rooms</h2>" + self.BODY))


if __name__ == "__main__":
    unittest.main()
